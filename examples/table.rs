//! Deterministic proof-of-work table: prints `(m, n, A(m, n), digits)` for a
//! documented case list and asserts every expected value in code.
//!
//! Run with `cargo run --release --example table`.

use ackermann_function::{ackermann, decimal_digits, digit_count_ackermann};

/// `(m, n, expected A(m, n), expected decimal digits)`.
///
/// `None` for the value means the value exceeds `u64::MAX`; `None` for the
/// digit count means this crate does not compute it.
const CASES: [(u32, u64, Option<u64>, Option<u64>); 16] = [
    (0, 0, Some(1), Some(1)),
    (0, 5, Some(6), Some(1)),
    (1, 1, Some(3), Some(1)),
    (1, 10, Some(12), Some(2)),
    (2, 3, Some(9), Some(1)),
    (2, 10, Some(23), Some(2)),
    (3, 3, Some(61), Some(2)),
    (3, 6, Some(509), Some(3)),
    (3, 9, Some(4093), Some(4)),
    (3, 61, Some(18_446_744_073_709_551_613), Some(20)),
    (4, 0, Some(13), Some(2)),
    (4, 1, Some(65_533), Some(5)),
    (4, 2, None, Some(19_729)),
    (4, 3, None, None),
    (5, 0, Some(65_533), Some(5)),
    (5, 1, None, None),
];

fn main() {
    // Headline values, asserted explicitly as well as through the table loop.
    assert_eq!(ackermann(3, 9), Some(4093), "A(3, 9)");
    assert_eq!(ackermann(4, 1), Some(65_533), "A(4, 1)");
    assert_eq!(ackermann(4, 2), None, "A(4, 2) overflows u64");
    assert_eq!(digit_count_ackermann(4, 2), Some(19_729), "digits(A(4, 2))");

    println!("Ackermann function proof-of-work table");
    println!();
    println!("{:>4}  {:>4}  {:>20}  digits", "m", "n", "A(m,n)");
    println!("{}", "─".repeat(52));

    for (m, n, expected_value, expected_digits) in CASES {
        let actual_value = ackermann(m, n);
        let actual_digits = digit_count_ackermann(m, n);
        assert_eq!(actual_value, expected_value, "A({m}, {n})");
        assert_eq!(actual_digits, expected_digits, "digits of A({m}, {n})");
        if let Some(value) = actual_value {
            assert_eq!(actual_digits, Some(decimal_digits(value)));
        }

        let shown_value = match actual_value {
            Some(value) => value.to_string(),
            None => "> u64::MAX".to_string(),
        };
        let shown_digits = match actual_digits {
            Some(digits) => digits.to_string(),
            None => "—".to_string(),
        };
        println!("{m:>4}  {n:>4}  {shown_value:>20}  {shown_digits}");
    }

    println!();
    println!(
        "{} cases checked: every asserted value matched.",
        CASES.len()
    );
}
