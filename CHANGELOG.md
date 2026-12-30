# Changelog

All notable changes to `ackermann_function` are recorded here. The format
follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the
crate follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.1] - 2026-12-30

### Changed
- Metadata only: add `repository` (GitHub) and `homepage` (crates.io) links; no code changes.

## [0.2.0] - 2026-12-30

### Fixed
- **The binary no longer hangs on `A(1, 1)`.** The published 0.1.0 binary used
  an iterative evaluator with a `u64::MAX` sentinel and a memo map that looped
  forever: under `timeout 6` it printed only the three `m = 0` rows and exited
  124. The evaluator is replaced by checked closed forms for `m <= 3` plus a
  monotonicity proof of which `m >= 4` values fit in `u64`; `A(1, 1) = 3` and
  `A(2, 3) = 9` now complete immediately.
- **No silent `u64` wrap-around.** 0.1.0 used unchecked `n + 1` and could
  overflow (panic in debug, wrap in release). All arithmetic is checked now;
  values above `u64::MAX` return `None`.
- **Digit counts are exact.** 0.1.0 derived the table's digit counts from
  `val as f64`; values that fit in `u64` now use exact integer digit counting.

### Added
- Library target (`src/lib.rs`) with:
  - `ackermann(m, n) -> Option<u64>` — exact `u64` value, `Some` exactly when
    the value fits in `u64`.
  - `closed_form(m, n) -> Option<u64>` — checked closed forms for `m <= 3`.
  - `digit_count_ackermann(m, n) -> Option<u64>` — exact digit count for
    `u64` values, and `19_729` for `A(4, 2)`.
  - `ackermann_iterative(m, n) -> Option<u64>` — direct recurrence evaluator
    with explicit continuation frames, no sentinel, bounded by
    `ITERATIVE_STEP_BUDGET = 2_000_000`.
  - `decimal_digits(value: u64) -> u64`.
- `examples/table.rs` — deterministic 16-case proof-of-work table with
  in-code assertions (including `A(3, 9) = 4093`, `A(4, 1) = 65_533`,
  `digit_count_ackermann(4, 2) = Some(19_729)`).
- `examples/timing.rs` — timing evidence for the headline cases.
- Integration tests: `tests/ackermann.rs` (closed forms against an
  independent `u128` reference for `m = 0..=3, n = 0..=80`, `u64::MAX`
  boundaries, overflow `None`s, the `A(1, 1)` / `A(2, 3)` hang regression,
  iterative-vs-naive-recursion cross-check, digit counts) and
  `tests/cli.rs` + `tests/golden_stdout.txt` (binary stdout matches golden).
- Crate-level and per-item rustdoc with 7 doctests.
- `README.md` (quick start, recurrence, known-values table, complexity/limits,
  examples) and `RESULTS.md` (commands, measured outputs, timings, evidence
  labels).
- Manifest metadata: `description`, `documentation =
  "https://docs.rs/ackermann_function"`, `readme = "README.md"`,
  `keywords`, `categories`.

### Changed
- Version `0.1.0` -> `0.2.0`.
- `src/main.rs` now uses the library; the table layout is unchanged, with
  exact digit counts and the `A(4, 2)` note driven by
  `digit_count_ackermann(4, 2) = Some(19_729)`.

### Limitations
- Exact `u64` values only; no big-integer arithmetic. `A(4, 2)` and every
  larger value return `None` from `ackermann`.
- `digit_count_ackermann(4, 2)` is the crate's only floating-point step
  (`floor(65536 * log10(2)) + 1` in `f64`); the fractional part is about
  `0.302` and the `f64` error is below `1e-10`, so the floor is unambiguous,
  and the result is pinned by a test. Other values beyond `u64` return
  `None`.
- `ackermann_iterative` is bounded by `ITERATIVE_STEP_BUDGET` and returns
  `None` when more steps are needed (for example `A(3, 9)`).
- `repository` and `homepage` are omitted: the GitHub API check for
  `SuperInstance/ackermann_function` answered 404 on 2026-12-30, and no
  unverified URL was invented.
- Zero dependencies, no `unsafe`, edition 2024; MSRV was not measured on an
  older toolchain (tested with rustc/cargo 1.99.1).

## [0.1.0]

Published baseline tarball; the tarball records no release date. Binary-only
`Ackermann Function` table using a memoised iterative evaluator with a
`u64::MAX` sentinel. It hangs on `A(1, 1)`; no library, tests, README, or
examples.
