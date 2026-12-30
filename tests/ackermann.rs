//! Integration tests for the public API: closed forms, overflow bounds,
//! the 0.1.0 hang regression, digit counts, and the direct recurrence engine.

use ackermann_function::{
    ITERATIVE_STEP_BUDGET, ackermann, ackermann_iterative, closed_form, decimal_digits,
    digit_count_ackermann,
};
use std::time::{Duration, Instant};

/// Independent reference for the closed forms, evaluated in `u128` so that
/// the expected value is not produced by the code under test.
fn expected_closed_form(m: u32, n: u64) -> Option<u64> {
    let n = u128::from(n);
    let value = match m {
        0 => n + 1,
        1 => n + 2,
        2 => 2 * n + 3,
        3 => {
            let exponent = n + 3;
            if exponent >= 128 {
                return None;
            }
            (1u128 << exponent) - 3
        }
        _ => return None,
    };
    u64::try_from(value).ok()
}

#[test]
fn closed_forms_match_independent_u128_reference() {
    for m in 0..=3 {
        for n in 0..=80 {
            let expected = expected_closed_form(m, n);
            assert_eq!(closed_form(m, n), expected, "closed_form({m}, {n})");
            assert_eq!(ackermann(m, n), expected, "ackermann({m}, {n})");
        }
    }
}

#[test]
fn known_values_and_overflow_bounds() {
    assert_eq!(ackermann(0, 0), Some(1));
    assert_eq!(ackermann(0, 5), Some(6));
    assert_eq!(ackermann(1, 1), Some(3));
    assert_eq!(ackermann(1, 5), Some(7));
    assert_eq!(ackermann(2, 2), Some(7));
    assert_eq!(ackermann(2, 3), Some(9));
    assert_eq!(ackermann(2, 5), Some(13));
    assert_eq!(ackermann(3, 3), Some(61));
    assert_eq!(ackermann(3, 5), Some(253));
    assert_eq!(ackermann(3, 6), Some(509));
    assert_eq!(ackermann(3, 9), Some(4093));
    assert_eq!(ackermann(3, 61), Some(u64::MAX - 2)); // 2^64 - 3
    assert_eq!(ackermann(3, 62), None); // 2^65 - 3
    assert_eq!(ackermann(4, 0), Some(13));
    assert_eq!(ackermann(4, 1), Some(65_533));
    assert_eq!(ackermann(4, 2), None); // 2^65536 - 3
    assert_eq!(ackermann(5, 0), Some(65_533));
    assert_eq!(ackermann(5, 1), None);
    assert_eq!(ackermann(6, 0), None);
    assert_eq!(ackermann(u32::MAX, u64::MAX), None);
}

#[test]
fn closed_form_boundaries_at_u64_max() {
    assert_eq!(closed_form(0, u64::MAX - 1), Some(u64::MAX));
    assert_eq!(closed_form(0, u64::MAX), None);
    assert_eq!(closed_form(1, u64::MAX - 2), Some(u64::MAX));
    assert_eq!(closed_form(1, u64::MAX - 1), None);
    let max_m2 = (u64::MAX - 3) / 2;
    assert_eq!(closed_form(2, max_m2), Some(u64::MAX));
    assert_eq!(closed_form(2, max_m2 + 1), None);
    assert_eq!(closed_form(3, 61), Some(u64::MAX - 2));
    assert_eq!(closed_form(3, 62), None);
    assert_eq!(closed_form(4, 0), None);
    assert_eq!(closed_form(u32::MAX, 0), None);

    assert_eq!(ackermann(0, u64::MAX), None);
    assert_eq!(ackermann(1, u64::MAX - 1), None);
    assert_eq!(ackermann(2, max_m2 + 1), None);
    assert_eq!(ackermann(3, u64::MAX), None);
}

#[test]
fn regression_hang_a11_and_a23_complete_quickly() {
    let start = Instant::now();
    assert_eq!(ackermann(1, 1), Some(3));
    assert_eq!(ackermann(2, 3), Some(9));
    // The published 0.1.0 binary spun forever on A(1, 1); these calls are
    // O(1) closed forms now, so five seconds is a generous sanity bound.
    assert!(start.elapsed() < Duration::from_secs(5));
}

/// Naive recursive definition, used only on tiny inputs as an independent
/// oracle for the iterative evaluator.
fn naive_recursive(m: u32, n: u64) -> u64 {
    match (m, n) {
        (0, n) => n + 1,
        (m, 0) => naive_recursive(m - 1, 1),
        (m, n) => naive_recursive(m - 1, naive_recursive(m, n - 1)),
    }
}

#[test]
fn iterative_engine_matches_naive_recursion_on_tiny_inputs() {
    for m in 0..=3 {
        for n in 0..=4 {
            assert_eq!(
                ackermann_iterative(m, n),
                Some(naive_recursive(m, n)),
                "ackermann_iterative({m}, {n})"
            );
        }
    }
}

#[test]
fn iterative_engine_matches_closed_forms_within_budget() {
    for m in 0..=3 {
        for n in 0..=5 {
            assert_eq!(
                ackermann_iterative(m, n),
                closed_form(m, n),
                "ackermann_iterative({m}, {n})"
            );
        }
    }
    const { assert!(ITERATIVE_STEP_BUDGET >= 258_601) }; // enough for A(3, 6)
    // A(3, 9) needs millions of raw recurrence steps, so the budget stops it.
    assert_eq!(ackermann_iterative(3, 9), None);
    // Overflow is reported as None as well.
    assert_eq!(ackermann_iterative(0, u64::MAX), None);
}

#[test]
fn digit_counts() {
    assert_eq!(digit_count_ackermann(0, 0), Some(1));
    assert_eq!(digit_count_ackermann(2, 3), Some(1)); // 9
    assert_eq!(digit_count_ackermann(3, 6), Some(3)); // 509
    assert_eq!(digit_count_ackermann(3, 9), Some(4)); // 4093
    assert_eq!(digit_count_ackermann(3, 61), Some(20)); // 18446744073709551613
    assert_eq!(digit_count_ackermann(4, 0), Some(2)); // 13
    assert_eq!(digit_count_ackermann(4, 1), Some(5)); // 65533
    assert_eq!(digit_count_ackermann(5, 0), Some(5)); // 65533
    assert_eq!(digit_count_ackermann(4, 2), Some(19_729)); // 2^65536 - 3
    assert_eq!(digit_count_ackermann(4, 3), None);
    assert_eq!(digit_count_ackermann(5, 1), None);
    assert_eq!(digit_count_ackermann(3, 62), None);
}

#[test]
fn a42_digit_count_derivation_is_stable() {
    // A(4, 2) = 2^65536 - 3; 2^65536 ends in 6 so subtracting 3 does not
    // borrow. floor(65536 * log10(2)) + 1 must equal 19729.
    let scaled = 65_536.0_f64 * 2.0_f64.log10();
    let fraction = scaled - scaled.floor();
    assert!(fraction > 0.25 && fraction < 0.35, "fraction = {fraction}");
    assert_eq!(scaled.floor() as u64 + 1, 19_729);
    assert_eq!(digit_count_ackermann(4, 2), Some(19_729));
}

#[test]
fn decimal_digits_boundaries() {
    assert_eq!(decimal_digits(0), 1);
    assert_eq!(decimal_digits(9), 1);
    assert_eq!(decimal_digits(10), 2);
    assert_eq!(decimal_digits(65_533), 5);
    assert_eq!(decimal_digits(u64::MAX), 20);
}
