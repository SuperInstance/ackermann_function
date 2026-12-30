# ackermann_function

Exact `u64` values, closed forms and decimal digit counts for the Ackermann
function `A(m, n)` — zero dependencies, no `unsafe`, iterative, and
overflow-aware.

The Ackermann function is the classic total recursive function that is not
primitive recursive: its values grow faster than any fixed-height tower of
exponentials. Version **0.2.0** replaces the 0.1.0 binary's `u64::MAX`-sentinel
evaluator (which hung on `A(1, 1)`) with checked closed forms for `m <= 3`
and a proof of exactly which larger values fit in `u64`.

Install: `cargo add ackermann_function`
API docs: <https://docs.rs/ackermann_function>

## Quick start

```rust
use ackermann_function::{ackermann, closed_form, digit_count_ackermann};

// Exact values for everything that fits in u64:
assert_eq!(ackermann(0, 0), Some(1));
assert_eq!(ackermann(1, 1), Some(3));   // regression: 0.1.0 hung here
assert_eq!(ackermann(2, 3), Some(9));
assert_eq!(ackermann(3, 9), Some(4093));
assert_eq!(ackermann(4, 1), Some(65_533));
assert_eq!(ackermann(5, 0), Some(65_533));

// Overflow is None, never a wrapped or truncated value:
assert_eq!(ackermann(3, 62), None);     // 2^65 - 3
assert_eq!(ackermann(4, 2), None);      // 2^65536 - 3

// Closed forms for the first four rows, with checked arithmetic:
assert_eq!(closed_form(3, 9), Some(4093));
assert_eq!(closed_form(3, 61), Some(u64::MAX - 2)); // 2^64 - 3 still fits

// A(4, 2) = 2^65536 - 3 has 19,729 decimal digits:
assert_eq!(digit_count_ackermann(4, 2), Some(19_729));
```

## Recurrence

```text
A(0, n) = n + 1
A(m, 0) = A(m - 1, 1)                    for m > 0
A(m, n) = A(m - 1, A(m, n - 1))         for m > 0, n > 0
```

Closed forms for `m <= 3`:

| `m` | `A(m, n)` | fits `u64` when |
|-----|-----------|-----------------|
| 0 | `n + 1` | `n <= u64::MAX - 1` |
| 1 | `n + 2` | `n <= u64::MAX - 2` |
| 2 | `2n + 3` | `n <= (u64::MAX - 3) / 2` |
| 3 | `2^(n + 3) - 3` | `n <= 61` (`A(3, 61) = u64::MAX - 2`) |

Then `A(4, n) = 2 ↑↑ (n + 3) - 3` (Knuth up-arrows):
`A(4, 0) = 13`, `A(4, 1) = 65_533`, `A(4, 2) = 2^65536 - 3` (19,729
digits). Since `A(m, n)` is strictly increasing in both arguments and
`A(4, 2) > u64::MAX`, the only values with `m >= 4` that fit in `u64` are
`A(4, 0) = 13`, `A(4, 1) = 65_533` and `A(5, 0) = 65_533`.

## Known values

| `(m, n)` | `A(m, n)` | digits | `ackermann(m, n)` | `digit_count_ackermann(m, n)` |
|----------|-----------|--------|--------------------|-------------------------------|
| `(0, 0)` | `1` | 1 | `Some(1)` | `Some(1)` |
| `(0, 5)` | `6` | 1 | `Some(6)` | `Some(1)` |
| `(1, 1)` | `3` | 1 | `Some(3)` | `Some(1)` |
| `(1, 10)` | `12` | 2 | `Some(12)` | `Some(2)` |
| `(2, 3)` | `9` | 1 | `Some(9)` | `Some(1)` |
| `(2, 10)` | `23` | 2 | `Some(23)` | `Some(2)` |
| `(3, 3)` | `61` | 2 | `Some(61)` | `Some(2)` |
| `(3, 6)` | `509` | 3 | `Some(509)` | `Some(3)` |
| `(3, 9)` | `4093` | 4 | `Some(4093)` | `Some(4)` |
| `(3, 61)` | `18446744073709551613` | 20 | `Some(18446744073709551613)` | `Some(20)` |
| `(4, 0)` | `13` | 2 | `Some(13)` | `Some(2)` |
| `(4, 1)` | `65533` | 5 | `Some(65533)` | `Some(5)` |
| `(4, 2)` | `2^65536 - 3` | 19729 | `None` | `Some(19729)` |
| `(4, 3)` | `2^(2^65536) - 3` | not computed | `None` | `None` |
| `(5, 0)` | `65533` | 5 | `Some(65533)` | `Some(5)` |
| `(5, 1)` | `A(4, 65533)` | not computed | `None` | `None` |

## Complexity and limits

* `ackermann(m, n)` is a constant-time dispatch over checked closed forms and
  the three known `m >= 4` values. It returns `Some` exactly when the value
  fits in `u64`, and never panics, wraps, or loops.
* `closed_form(m, n)` is constant time and covers only `m <= 3`; it returns
  `None` for `m > 3` or overflow.
* `ackermann_iterative(m, n)` evaluates the raw recurrence with an explicit
  continuation stack (no sentinel values, checked arithmetic), bounded by
  `ITERATIVE_STEP_BUDGET = 2_000_000` steps. It returns `None` on overflow
  or when the budget is exhausted. Small inputs are exact: `A(1, 1) = 3` takes
  7 steps, `A(2, 3) = 9` takes 69, `A(3, 3) = 61` takes 3,677,
  `A(3, 5) = 253` takes 63,781, and `A(3, 6) = 509` takes 258,601.
  `A(3, 9) = 4093` needs millions of raw steps, so use `ackermann` or
  `closed_form` for it.
* No big-integer arithmetic: values above `u64::MAX` are `None`.
* `digit_count_ackermann` is exact integer arithmetic for `u64` values. The
  single exception is `A(4, 2)`, whose `19_729` digits come from
  `floor(65536 * log10(2)) + 1` evaluated in `f64`; the product is about
  `19728.3018`, and the `f64` error (below `1e-10`) is far smaller than the
  fractional part (about `0.302`), so the floor is unambiguous. No other value
  beyond `u64` has a digit count in this crate.
* `m` is `u32`, `n` is `u64`; edition 2024; zero dependencies; no `unsafe`.

## Command-line table

`cargo run --release` prints the deterministic table:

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

## Examples and tests

```bash
cargo run --release --example table    # deterministic 16-case table with in-code assertions
cargo run --release --example timing   # timing evidence for A(3,9), A(4,1), digits(A(4,2))
cargo test                             # unit + integration + doctests
cargo test --release
cargo test --doc
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

Measured outputs, timings, the `A(4, 2)` digit derivation and evidence labels
are recorded in [RESULTS.md](RESULTS.md). Release history is in
[CHANGELOG.md](CHANGELOG.md).

## License

MIT.
