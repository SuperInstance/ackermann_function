//! Exact values, closed forms and decimal digit counts for the Ackermann
//! function `A(m, n)` — zero dependencies, no `unsafe`, iterative (no deep
//! recursion), and overflow-aware.
//!
//! # Definition
//!
//! For integers `m >= 0`, `n >= 0`:
//!
//! ```text
//! A(0, n) = n + 1
//! A(m, 0) = A(m - 1, 1)                    for m > 0
//! A(m, n) = A(m - 1, A(m, n - 1))         for m > 0, n > 0
//! ```
//!
//! The function is total recursive but not primitive recursive: its values
//! grow faster than any fixed-height tower of exponentials. Version 0.1.0 of
//! this crate evaluated the recurrence with a `u64::MAX` sentinel that looped
//! forever on `A(1, 1)`; this version resolves the first four rows with
//! checked closed forms and bounds the rest with a monotonicity argument, so
//! every input returns promptly.
//!
//! # Closed forms
//!
//! For `m <= 3` the recurrence collapses to closed forms, which
//! [`closed_form`] evaluates with checked integer arithmetic:
//!
//! | `m` | `A(m, n)` | fits `u64` when |
//! |-----|-----------|-----------------|
//! | 0 | `n + 1` | `n <= u64::MAX - 1` |
//! | 1 | `n + 2` | `n <= u64::MAX - 2` |
//! | 2 | `2n + 3` | `n <= (u64::MAX - 3) / 2` |
//! | 3 | `2^(n + 3) - 3` | `n <= 61` (`A(3, 61) = u64::MAX - 2`) |
//!
//! The next rows start `A(4, 0) = A(3, 1) = 13`,
//! `A(4, 1) = A(3, 13) = 65_533`, `A(4, 2) = 2^65536 - 3` (19,729 decimal
//! digits) and `A(5, 0) = A(4, 1) = 65_533`; beyond that the values pass
//! `u64::MAX` almost immediately.
//!
//! # Growth and what fits in `u64`
//!
//! `A(4, n) = 2 ↑↑ (n + 3) - 3` (Knuth up-arrows), so `A(4, 2) = 2^65536 - 3`
//! already exceeds `u64::MAX` (`2^64 - 1`). `A(m, n)` is strictly increasing
//! in both arguments, so:
//!
//! * `A(4, 2) = 2^65536 - 3 > u64::MAX`;
//! * `A(5, 1) = A(4, A(5, 0)) = A(4, 65_533) > A(4, 2)`;
//! * `A(6, 0) = A(5, 1) > u64::MAX`.
//!
//! Therefore the only values with `m >= 4` that fit in `u64` are
//! `A(4, 0) = 13`, `A(4, 1) = 65_533` and `A(5, 0) = 65_533`.
//! [`ackermann`] returns `Some` for exactly the pairs whose value fits in
//! `u64` and `None` for every other pair — never a wrapped or truncated
//! value.
//!
//! # Limitations
//!
//! * Results are exact `u64` values only. Values above `u64::MAX` (including
//!   `A(4, 2)`) are reported as `None`; the crate does not do big-integer
//!   arithmetic.
//! * [`digit_count_ackermann`] uses exact integer arithmetic for every value
//!   that fits in `u64`, and computes `A(4, 2)`'s 19,729 digits from
//!   `floor(65536 * log10(2)) + 1` in `f64`. That floating-point floor is
//!   safe because the fractional part is about `0.3018`, far larger than the
//!   `f64` error (below `1e-10` in the product); every other value beyond
//!   `u64` returns `None`.
//! * [`ackermann_iterative`] evaluates the raw recurrence with an explicit
//!   continuation stack and a deterministic step budget; it agrees with the
//!   closed forms on small inputs and returns `None` if the budget runs out.
//!   Prefer [`ackermann`], which is exact and immediate for every input this
//!   crate answers.
//! * `m` is a `u32` and `n` is a `u64`; negative arguments do not exist.
//!
//! # Examples
//!
//! ```
//! use ackermann_function::{ackermann, closed_form, digit_count_ackermann};
//!
//! assert_eq!(ackermann(0, 0), Some(1));
//! assert_eq!(ackermann(1, 1), Some(3)); // regression: 0.1.0 hung here
//! assert_eq!(ackermann(2, 3), Some(9));
//! assert_eq!(ackermann(3, 9), Some(4093));
//! assert_eq!(ackermann(4, 1), Some(65_533));
//! assert_eq!(ackermann(4, 2), None); // 2^65536 - 3 > u64::MAX
//!
//! assert_eq!(closed_form(3, 9), Some(4093));
//! assert_eq!(digit_count_ackermann(4, 2), Some(19_729));
//! ```

/// Maximum number of evaluation steps [`ackermann_iterative`] may take before
/// returning `None`.
///
/// One step is one descent or one continuation-frame dispatch. The budget
/// keeps the direct recurrence evaluator deterministic and bounded: the
/// largest case the integration tests run through it, `A(3, 6) = 509`, takes
/// 258,601 steps, while `A(3, 9) = 4093` would need millions.
pub const ITERATIVE_STEP_BUDGET: u64 = 2_000_000;

/// Outcome of the direct recurrence evaluation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Eval {
    Value(u64),
    Overflow,
    BudgetExhausted,
}

/// Continuation frame for the direct recurrence evaluator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Frame {
    /// `A(m, 0) = A(m - 1, 1)`: the pending child result is the whole answer.
    ReturnToCaller,
    /// `A(m, n)` with `n >= 1`: once the pending `A(m, n - 1)` returns `x`,
    /// the answer is `A(m - 1, x)`, which re-enters the descent loop.
    ApplyArgument { m: u32 },
}

/// Evaluates the definition directly with an explicit continuation stack.
///
/// Returns the outcome together with the number of steps taken. No sentinel
/// values are stored: every pending piece of work is a `Frame`, and every
/// arithmetic operation is checked.
fn eval_iterative(m: u32, n: u64, budget: u64) -> (Eval, u64) {
    let mut frames: Vec<Frame> = Vec::new();
    let mut call = (m, n);
    let mut steps: u64 = 0;

    'descend: loop {
        // Expand the recurrence until the base case A(0, n) = n + 1.
        let value = loop {
            steps += 1;
            if steps > budget {
                return (Eval::BudgetExhausted, steps);
            }
            let (cm, cn) = call;
            if cm == 0 {
                match cn.checked_add(1) {
                    Some(v) => break v,
                    None => return (Eval::Overflow, steps),
                }
            }
            if cn == 0 {
                frames.push(Frame::ReturnToCaller);
                call = (cm - 1, 1);
            } else {
                frames.push(Frame::ApplyArgument { m: cm });
                call = (cm, cn - 1);
            }
        };

        // Feed the finished value up through the pending frames.
        loop {
            steps += 1;
            if steps > budget {
                return (Eval::BudgetExhausted, steps);
            }
            match frames.pop() {
                None => return (Eval::Value(value), steps),
                Some(Frame::ReturnToCaller) => {}
                Some(Frame::ApplyArgument { m }) => {
                    call = (m - 1, value);
                    continue 'descend;
                }
            }
        }
    }
}

/// Number of decimal digits in `value` (1 for `0..=9`).
///
/// # Examples
///
/// ```
/// use ackermann_function::decimal_digits;
///
/// assert_eq!(decimal_digits(0), 1);
/// assert_eq!(decimal_digits(65_533), 5);
/// assert_eq!(decimal_digits(u64::MAX), 20);
/// ```
pub fn decimal_digits(mut value: u64) -> u64 {
    let mut digits = 1;
    while value >= 10 {
        value /= 10;
        digits += 1;
    }
    digits
}

/// Closed-form values of `A(m, n)` for `m <= 3`, with checked arithmetic.
///
/// | `m` | `A(m, n)` |
/// |-----|-----------|
/// | 0 | `n + 1` |
/// | 1 | `n + 2` |
/// | 2 | `2n + 3` |
/// | 3 | `2^(n + 3) - 3` |
///
/// Returns `None` when `m > 3` (this helper only covers the closed-form
/// rows; see [`ackermann`] for `m >= 4`) or when the exact value does not
/// fit in `u64`. In particular `A(3, 61) = 2^64 - 3 = u64::MAX - 2` still
/// fits, while `A(3, 62) = 2^65 - 3` does not.
///
/// # Examples
///
/// ```
/// use ackermann_function::closed_form;
///
/// assert_eq!(closed_form(0, 5), Some(6));
/// assert_eq!(closed_form(1, 5), Some(7));
/// assert_eq!(closed_form(2, 5), Some(13));
/// assert_eq!(closed_form(3, 9), Some(4093));
/// assert_eq!(closed_form(3, 61), Some(u64::MAX - 2));
/// assert_eq!(closed_form(3, 62), None); // 2^65 - 3 overflows u64
/// assert_eq!(closed_form(4, 0), None); // not a closed-form row
/// ```
pub fn closed_form(m: u32, n: u64) -> Option<u64> {
    match m {
        0 => n.checked_add(1),
        1 => n.checked_add(2),
        2 => n.checked_mul(2)?.checked_add(3),
        3 => {
            // A(3, n) = 2^(n + 3) - 3. The exponent n + 3 == 64 gives
            // 2^64 - 3 = u64::MAX - 2, which still fits; 65 and above overflow.
            let exponent = n.checked_add(3)?;
            if exponent == 64 {
                Some(u64::MAX - 2)
            } else if exponent < 64 {
                Some((1u64 << (exponent as u32)) - 3)
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Computes `A(m, n)` exactly, or returns `None` when the value exceeds
/// [`u64::MAX`].
///
/// The result is `Some` for exactly those pairs whose value fits in `u64`:
///
/// * every `m <= 3` for which [`closed_form`] fits;
/// * `A(4, 0) = 13`, `A(4, 1) = 65_533` and `A(5, 0) = 65_533`.
///
/// Every other pair is `None`, and this is not a heuristic: `A` is strictly
/// increasing in both arguments and `A(4, 2) = 2^65536 - 3 > u64::MAX`, so
/// every pair outside the list above overflows `u64`. The function uses
/// checked arithmetic and never panics or loops.
///
/// # Examples
///
/// ```
/// use ackermann_function::ackermann;
///
/// assert_eq!(ackermann(0, 0), Some(1));
/// assert_eq!(ackermann(1, 1), Some(3));
/// assert_eq!(ackermann(2, 3), Some(9));
/// assert_eq!(ackermann(3, 9), Some(4093));
/// assert_eq!(ackermann(4, 0), Some(13));
/// assert_eq!(ackermann(4, 1), Some(65_533));
/// assert_eq!(ackermann(5, 0), Some(65_533));
/// ```
///
/// Overflowed values are `None`, never wrapped:
///
/// ```
/// use ackermann_function::ackermann;
///
/// assert_eq!(ackermann(3, 62), None); // 2^65 - 3
/// assert_eq!(ackermann(4, 2), None); // 2^65536 - 3
/// assert_eq!(ackermann(5, 1), None); // A(4, 65533)
/// assert_eq!(ackermann(6, 0), None); // A(5, 1)
/// assert_eq!(ackermann(0, u64::MAX), None); // u64::MAX + 1
/// ```
pub fn ackermann(m: u32, n: u64) -> Option<u64> {
    if m <= 3 {
        return closed_form(m, n);
    }
    match (m, n) {
        // A(4, 0) = A(3, 1) = 13.
        (4, 0) => Some(13),
        // A(4, 1) = A(3, 13) = 2^16 - 3.
        (4, 1) => Some(65_533),
        // A(5, 0) = A(4, 1).
        (5, 0) => Some(65_533),
        // A(4, n >= 2) >= A(4, 2) > u64::MAX, and monotonicity in both
        // arguments covers every remaining (m, n).
        _ => None,
    }
}

/// Decimal digit count of `A(m, n)` when it is known.
///
/// Returns `Some` for:
///
/// * every pair where [`ackermann`] returns a `u64` value (exact integer
///   digit count via [`decimal_digits`]);
/// * `A(4, 2) = 2^65536 - 3`, which has `19_729` decimal digits.
///
/// `None` otherwise: every other value beyond `u64` has a digit count that
/// this crate does not compute (for `A(4, 3)` the digit count itself is
/// astronomically larger than `u64`).
///
/// # Precision caveat for `A(4, 2)`
///
/// `A(4, 2) = 2^65536 - 3`. Since `65536` is a multiple of 4,
/// `2^65536` ends in `6`, so subtracting 3 needs no borrow and does not
/// change the digit count: `floor(65536 * log10(2)) + 1`. The crate computes
/// this in `f64`; the product is about `19728.3018`, and the `f64` error is
/// below `1e-10`, so the floor is unambiguous. A 100-digit decimal
/// evaluation gives `19728.3017958346716095...`, and the result is pinned by
/// a test against `19_729`. This is the only floating-point step in the
/// crate; every other digit count is exact integer arithmetic.
///
/// # Examples
///
/// ```
/// use ackermann_function::digit_count_ackermann;
///
/// assert_eq!(digit_count_ackermann(2, 3), Some(1)); // A(2, 3) = 9
/// assert_eq!(digit_count_ackermann(3, 9), Some(4)); // A(3, 9) = 4093
/// assert_eq!(digit_count_ackermann(4, 1), Some(5)); // A(4, 1) = 65533
/// assert_eq!(digit_count_ackermann(4, 2), Some(19_729)); // 2^65536 - 3
/// assert_eq!(digit_count_ackermann(4, 3), None);
/// assert_eq!(digit_count_ackermann(5, 1), None);
/// ```
pub fn digit_count_ackermann(m: u32, n: u64) -> Option<u64> {
    if let Some(value) = ackermann(m, n) {
        return Some(decimal_digits(value));
    }
    if (m, n) == (4, 2) {
        // A(4, 2) = 2^65536 - 3. 2^65536 ends in 6, so subtracting 3 borrows
        // nothing and leaves the digit count at floor(65536 * log10(2)) + 1.
        let scaled = 65_536.0_f64 * 2.0_f64.log10();
        // Fractional part ~0.3018; f64 error of the product is below 1e-10.
        return Some(scaled.floor() as u64 + 1);
    }
    None
}

/// Evaluates the Ackermann recurrence directly with an explicit continuation
/// stack, bounded by [`ITERATIVE_STEP_BUDGET`].
///
/// The recurrence is expanded by pushing one continuation frame per pending call and
/// unwinding when `A(0, n) = n + 1` is reached; there are no sentinel values
/// and every arithmetic operation is checked. This is the readable reference
/// evaluator for the definition; for large `n` it is deliberately slower
/// than the closed forms, and it returns `None` when the value overflows
/// `u64` or when the step budget runs out.
///
/// # Examples
///
/// ```
/// use ackermann_function::{ackermann, ackermann_iterative, ITERATIVE_STEP_BUDGET};
///
/// assert_eq!(ackermann_iterative(0, 0), Some(1));
/// assert_eq!(ackermann_iterative(1, 1), Some(3));
/// assert_eq!(ackermann_iterative(2, 3), Some(9));
/// assert_eq!(ackermann_iterative(3, 5), Some(253));
/// assert_eq!(ackermann_iterative(3, 5), ackermann(3, 5));
///
/// // The budget is finite and deterministic: a zero budget stops at once.
/// assert!(ITERATIVE_STEP_BUDGET > 0);
/// ```
pub fn ackermann_iterative(m: u32, n: u64) -> Option<u64> {
    match eval_iterative(m, n, ITERATIVE_STEP_BUDGET).0 {
        Eval::Value(value) => Some(value),
        Eval::Overflow | Eval::BudgetExhausted => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iterative_step_counts_stay_within_budget() {
        // Deterministic step counts for the direct recurrence evaluator.
        for (m, n, expected_steps) in [
            (1, 1, 7),
            (2, 3, 69),
            (3, 3, 3677),
            (3, 5, 63_781),
            (3, 6, 258_601),
        ] {
            let (outcome, steps) = eval_iterative(m, n, ITERATIVE_STEP_BUDGET);
            assert_eq!(outcome, Eval::Value(closed_form(m, n).unwrap()));
            assert_eq!(steps, expected_steps, "steps for A({m}, {n})");
            assert!(steps <= ITERATIVE_STEP_BUDGET);
        }
    }

    #[test]
    fn iterative_distinguishes_overflow_budget_and_value() {
        assert_eq!(eval_iterative(0, u64::MAX, 100).0, Eval::Overflow);
        assert_eq!(eval_iterative(1, 1, 1).0, Eval::BudgetExhausted);
        assert_eq!(eval_iterative(1, 1, 100).0, Eval::Value(3));
    }
}
