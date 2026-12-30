//! Measures end-to-end call times for the headline cases.
//!
//! Timings are environment-dependent evidence, not a test. Run with
//! `cargo run --release --example timing`.

use ackermann_function::{
    ITERATIVE_STEP_BUDGET, ackermann, ackermann_iterative, decimal_digits, digit_count_ackermann,
};
use std::hint::black_box;
use std::time::Instant;

fn best_of_five<F: FnMut() -> u64>(label: &str, mut f: F) {
    let mut best = u128::MAX;
    for _ in 0..5 {
        let start = Instant::now();
        let value = black_box(f());
        let elapsed = start.elapsed().as_nanos();
        black_box(value);
        best = best.min(elapsed);
    }
    println!("{label:<34} {best:>8} ns  (best of 5)");
}

fn main() {
    println!("Ackermann function timing report");
    best_of_five("A(3, 9) = 4093", || ackermann(3, 9).unwrap());
    best_of_five("A(4, 1) = 65533", || ackermann(4, 1).unwrap());
    best_of_five("digits(A(4, 2)) = 19729", || {
        digit_count_ackermann(4, 2).unwrap()
    });

    let start = Instant::now();
    let value = ackermann_iterative(3, 5).unwrap();
    let elapsed = start.elapsed().as_micros();
    assert_eq!(value, 253);
    assert_eq!(decimal_digits(value), 3);
    println!();
    println!("direct recurrence A(3, 5) via explicit frames (budget {ITERATIVE_STEP_BUDGET}):");
    println!("  A(3, 5) = {value} in {elapsed} us (single call)");
}
