# RESULTS — `ackermann_function` 0.1.0 -> 0.2.0

Proof-of-work record for the 0.2.0 patch. Every command below was run in this
crate directory on 2026-12-30 (UTC) unless labelled otherwise. Evidence labels:

* **[proved]** — follows from the definition / checked arithmetic by argument
  written here.
* **[measured]** — observed output of a command run in this working copy.
* **[design]** — a choice made by this patch, not a mathematical fact.
* **[inferred]** — follows from a bound or reasoning, not independently
  measured.
* **[unverified]** — not checked here.

Environment **[measured]**: `cargo 1.99.1`, `rustc 1.99.1`, `clippy 0.1.99`,
`rustfmt 1.10.0-stable`, `x86_64-unknown-linux-gnu` (Ubuntu 26.04, WSL2),
`python3` with `decimal`.

## 1. Baseline defect (0.1.0) reproduced

Before rebuilding, the existing debug binary from the extracted 0.1.0 tarball
was run under a 6-second timeout:

```console
$ timeout 6 ./target/debug/ackermann_function; echo "EXIT:$?"
Ackermann Function A(m, n)

   m     n        A(m,n)  digits
────────────────────────────────────────────────
   0     0             1  1 digits
   0     5             6  1 digits
   0    10            11  2 digits
EXIT:124
```

**Observed [measured]:** only the three `m = 0` rows printed, then the process
spun until the timeout killed it (exit 124). Root cause (from the 0.1.0
source, `src/main.rs`): an iterative evaluator stored `u64::MAX` as a
"pending argument" sentinel in its work stack and, on popping a memoised
value, only repaired one specific parent shape; `A(1, 1)` leaves a frame the
loop never resolves. The same code also used unchecked `cn + 1` and an
`f64`-based digit count. **[proved by inspection of 0.1.0 source]**

## 2. Fixed implementation and proof of the bounds

The 0.2.0 library resolves `m <= 3` with checked closed forms and bounds
`m >= 4` by monotonicity.

Closed forms for `m <= 3` **[proved]** by induction from the recurrence
`A(0,n)=n+1`, `A(m,0)=A(m-1,1)`, `A(m,n)=A(m-1,A(m,n-1))`:

| `m` | `A(m, n)` | `u64` range |
|-----|-----------|-------------|
| 0 | `n + 1` | `n <= u64::MAX - 1` |
| 1 | `n + 2` | `n <= u64::MAX - 2` |
| 2 | `2n + 3` | `n <= (u64::MAX - 3) / 2` |
| 3 | `2^(n + 3) - 3` | `n <= 61`; `A(3, 61) = 2^64 - 3 = u64::MAX - 2` |

Orders beyond `m = 3` **[proved]**:

* `A(4, 0) = A(3, 1) = 2^4 - 3 = 13`.
* `A(4, 1) = A(3, A(4, 0)) = A(3, 13) = 2^16 - 3 = 65_533`.
* `A(4, n) = A(3, A(4, n - 1)) = 2^(A(4, n - 1) + 3) - 3` for `n >= 1`, hence
  `A(4, 2) = 2^65536 - 3`.
* `A(4, 2) > 2^64 - 1 = u64::MAX` because `65536 > 64`. `A(m, n)` is strictly
  increasing in both arguments (induction: `A(m, n) > A(m, n - 1)` and
  `A(m, 0) = A(m - 1, 1) > A(m - 1, 0)`), so:
  * `A(4, n) >= A(4, 2) > u64::MAX` for `n >= 2`;
  * `A(5, 0) = A(4, 1) = 65_533` fits, `A(5, 1) = A(4, A(5, 0)) = A(4, 65_533) > A(4, 2)` overflows, so `A(5, n)` overflows for `n >= 1`;
  * `A(6, 0) = A(5, 1) > u64::MAX`, so `A(m, n)` overflows for every `m >= 6`.

Thus `ackermann(m, n)` returns `Some` **exactly** for the pairs whose value
fits in `u64`: every `m <= 3` in range, plus `A(4, 0)`, `A(4, 1)`,
`A(5, 0)`. Everything else is `None`, with no wrap and no panic.
**[proved]**; pinned by `tests/ackermann.rs`.

The direct recurrence evaluator `ackermann_iterative` uses an explicit
continuation stack (`Frame::ReturnToCaller`, `Frame::ApplyArgument { m }`),
checked arithmetic, and a deterministic step budget
`ITERATIVE_STEP_BUDGET = 2_000_000`; it contains no sentinel values.
**[design]**

## 3. `A(4, 2)` digit count derivation

`A(4, 2) = 2^65536 - 3` **[proved]** (above).

1. `65536 ≡ 0 (mod 4)`, and powers of two end in `2, 4, 8, 6` cyclically, so
   `2^65536` ends in `6`. Subtracting 3 needs no borrow and does not change
   the digit count. **[proved]**
2. `2^65536` is not a power of ten, so its digit count is
   `floor(65536 * log10(2)) + 1`. **[proved]**
3. High-precision value computed with a 100-digit `decimal` `ln(2)/ln(10)`
   (series `ln(a) = 2 atanh((a-1)/(a+1))`): **[measured]**

   ```text
   log10(2)        = 0.3010299956639811952137388947244930267681898...
   65536*log10(2)  = 19728.3017958346716095275922046643750022...
   floor + 1       = 19729
   fractional part = 0.301795834671609527...
   ```

4. The crate computes the same expression in `f64`: **[measured]**
   `65536.0 * 2.0_f64.log10() = 19728.30179583467`.
   Error bound **[inferred/proved]**: `65536` is exact in `f64`;
   `|log10(2) - fl(log10 2)| <= 2^-53 * log10(2) ≈ 3.3e-17`; the product
   error from that is `<= 2.2e-12`, and the product's own rounding error is
   `<= 0.5 ulp ≈ 1.8e-12`, well below the `0.3018` distance to the nearest
   integer. Hence the `f64` floor is unambiguous and equals 19,729.
5. Pinned by test `a42_digit_count_derivation_is_stable` (asserts the
   fractional part is in `(0.25, 0.35)` and that `floor + 1 == 19_729`).

**Caveat:** this is the crate's only floating-point step. No big-integer
arithmetic is done; an independent big-integer computation of
`2^65536 - 3` was not run in Rust **[unverified]**, but the identity above
reduces the question to `floor(65536 * log10(2))`, which was checked at
100-digit precision. **[proved]**

## 4. Timings

Command: `cargo run --release --example timing` (three runs, then the built
`target/release/examples/timing` directly once). Each "best of 5" calls the
function through `std::hint::black_box` and keeps the minimum wall time of
five `Instant` measurements. **[measured]**

| run | `A(3, 9)` | `A(4, 1)` | `digits(A(4, 2))` | `ackermann_iterative(3, 5)` (single call) |
|-----|-----------|-----------|--------------------|--------------------------------------------|
| 1 | 30 ns | 30 ns | 30 ns | 30 µs |
| 2 | 20 ns | 30 ns | 30 ns | 34 µs |
| 3 | 20 ns | 20 ns | 20 ns | 30 µs |

Interpretation: `ackermann(3, 9)` and `ackermann(4, 1)` are single match
arms / checked closed forms, so their measured times (20–30 ns) are at the
resolution floor of the timer and `black_box`; this is a constant-time
dispatch, not a benchmark of the mathematical difficulty. Timings are
machine-dependent and not repeated across platforms **[unverified]**.
The direct recurrence evaluator takes 63,781 steps for `A(3, 5) = 253`
(measured in unit test, see §5) and about 30 µs in release.

End-to-end binary check:

```console
$ /usr/bin/time -f "elapsed=%es exit=%x" timeout 20 cargo run --quiet > /dev/null
elapsed=0.01s exit=0
```

**[measured]** The 0.2.0 binary prints all rows and exits 0 in 0.01 s; the
0.1.0 binary timed out (exit 124) after printing 3 rows (§1).

## 5. Tests and doctests

```console
$ cargo test
running 2 tests   (src/lib.rs unit: step counts, overflow/budget/value)
running 9 tests   (tests/ackermann.rs)
running 1 test    (tests/cli.rs)
Doc-tests ackermann_function
running 7 tests
```

All passed: **2 unit + 9 integration + 1 CLI + 7 doctests = 19 tests**
**[measured]**, in both debug and release. The 7 doctests are: crate-level
example, `ackermann` (two blocks: values and overflow), `closed_form`,
`digit_count_ackermann`, `decimal_digits`, and `ackermann_iterative`.

Deterministic step counts pinned by the unit test **[measured]**:
`A(1, 1) = 3` in 7 steps, `A(2, 3) = 9` in 69 steps, `A(3, 3) = 61` in
3,677 steps, `A(3, 5) = 253` in 63,781 steps, `A(3, 6) = 509` in 258,601
steps. `A(3, 9)` exceeds the 2,000,000-step budget under raw recurrence and
returns `None`, while `ackermann(3, 9)` returns `Some(4093)`.

Integration test coverage (`tests/ackermann.rs`):
* closed forms checked against an independent `u128` reference for
  `m = 0..=3`, `n = 0..=80`, via both `closed_form` and `ackermann`;
* `u64::MAX` boundary values for each row and `None` one past each boundary;
* known values and overflow `None`s (`A(4,0)=13`, `A(4,1)=65533`,
  `A(4,2)=None`, `A(5,0)=65533`, `A(5,1)=None`, `A(6,0)=None`);
* hang regression: `ackermann(1, 1) == Some(3)` and
  `ackermann(2, 3) == Some(9)` complete under a 5 s sanity bound;
* iterative engine matches naive recursive definition on tiny inputs and
  matches closed forms for `m = 0..=3`, `n = 0..=5`;
* digit counts, the `A(4, 2)` derivation stability check, and
  `decimal_digits` boundaries.

`tests/cli.rs` runs the built binary and compares stdout byte-for-byte with
`tests/golden_stdout.txt` (§6).

## 6. Golden stdout of the binary

Command: `cargo run --release` (or `cargo run`, same text). Stored as
`tests/golden_stdout.txt`. **[measured]**

```text
Ackermann Function A(m, n)

   m     n        A(m,n)  digits
────────────────────────────────────────────────
   0     0             1  1 digits
   0     5             6  1 digits
   0    10            11  2 digits
   1     1             3  1 digits
   1     5             7  1 digits
   1    10            12  2 digits
   2     2             7  1 digits
   2     5            13  2 digits
   2    10            23  2 digits
   3     3            61  2 digits
   3     5           253  3 digits
   3     6           509  3 digits
   4     1         65533  5 digits

A(4, 2) is too large to compute directly — it has 19729 decimal digits.
```

Header and separator match the 0.1.0 style; all 13 requested cases have rows,
and the trailing `A(4, 2)` note is driven by
`digit_count_ackermann(4, 2) = Some(19_729)`.

## 7. `examples/table.rs` output

Command: `cargo run --release --example table`. Every row is asserted in code
before printing; `A(3, 9) = 4093`, `A(4, 1) = 65533` and
`digit_count_ackermann(4, 2) = Some(19_729)` are also asserted explicitly.
**[measured]**

```text
Ackermann function proof-of-work table

   m     n                A(m,n)  digits
────────────────────────────────────────────────────
   0     0                     1  1
   0     5                     6  1
   1     1                     3  1
   1    10                    12  2
   2     3                     9  1
   2    10                    23  2
   3     3                    61  2
   3     6                   509  3
   3     9                  4093  4
   3    61  18446744073709551613  20
   4     0                    13  2
   4     1                 65533  5
   4     2            > u64::MAX  19729
   4     3            > u64::MAX  —
   5     0                 65533  5
   5     1            > u64::MAX  —

16 cases checked: every asserted value matched.
```

## 8. Gate results

All commands run in the crate directory. **[measured]**

| gate | result |
|------|--------|
| `cargo test` | PASS — 2 unit + 9 integration + 1 CLI + 7 doctests |
| `cargo test --release` | PASS — same 19 tests |
| `cargo test --doc` | PASS — 7 doctests |
| `cargo clippy --all-targets -- -D warnings` | PASS (clean) |
| `cargo fmt --check` | PASS (clean) |
| `cargo run --release --example table` | PASS — 16 cases asserted, table printed |
| `timeout 20 cargo run` | PASS — exit 0, elapsed 0.01 s, full table |
| `cargo package --allow-dirty --no-verify` | PASS — `ackermann_function-0.2.0.crate` in `target/package/` |
| `RUSTDOCFLAGS='-D warnings' cargo doc --no-deps` | PASS (extra check, clean) |

The final package filename is `ackermann_function-0.2.0.crate`; its size and
SHA-256 are recorded in `../OFIX-STATUS.md` (outside the package, to avoid a
self-referential file), and the package contains this `RESULTS.md`.

Manifest metadata **[measured]**: `documentation = "https://docs.rs/ackermann_function"`
(the crate name keeps its underscore), `readme = "README.md"`,
`keywords = ["ackermann", "mathematics", "algorithms", "recursion", "closed-form"]`,
`categories = ["algorithms", "mathematics"]`, `license = "MIT"`, edition 2024,
zero dependencies. `repository`/`homepage` were **omitted** because
`curl -s -o /dev/null -w '%{http_code}' -A 'superinstance-research-staging' https://api.github.com/repos/SuperInstance/ackermann_function`
returned `404` **[measured]**; no URL was invented. The tarball's
`Cargo.toml.orig` was moved to `../ackermann_function-Cargo.toml.orig` so
`cargo package` could run (cargo reserves that file name).

## 9. Not verified / open items

* Big-integer evaluation of `2^65536 - 3` itself (the 19,729-digit count is
  proved via the `log10` derivation, not by printing the number)
  **[unverified]**.
* Behaviour on Windows/macOS and on toolchains older than 1.99.1
  **[unverified]**; edition 2024 requires Rust 1.85 or newer **[inferred]**;
  MSRV was not measured.
* No `LICENSE` text file was added: the published 0.1.0 tarball contained none
  (only `license = "MIT"` in its manifest), and the patch keeps that metadata
  unchanged **[design]**.
* Publication was **not** performed; the parent publishes after gating
  **[design]**.
