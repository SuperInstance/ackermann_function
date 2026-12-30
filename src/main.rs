use ackermann_function::{ackermann, digit_count_ackermann};

fn main() {
    println!("Ackermann Function A(m, n)");
    println!();
    println!("{:>4}  {:>4}  {:>12}  digits", "m", "n", "A(m,n)");
    println!("{}", "─".repeat(48));

    let cases: [(u32, u64); 13] = [
        (0, 0),
        (0, 5),
        (0, 10),
        (1, 1),
        (1, 5),
        (1, 10),
        (2, 2),
        (2, 5),
        (2, 10),
        (3, 3),
        (3, 5),
        (3, 6),
        (4, 1),
    ];

    for (m, n) in cases {
        let value = match ackermann(m, n) {
            Some(value) => value.to_string(),
            None => "> u64::MAX".to_string(),
        };
        let digits = match digit_count_ackermann(m, n) {
            Some(digits) => format!("{digits} digits"),
            None => "unknown".to_string(),
        };
        println!("{m:>4}  {n:>4}  {value:>12}  {digits}");
    }

    // Show growth rate
    let digits = digit_count_ackermann(4, 2).unwrap_or(0);
    println!("\nA(4, 2) is too large to compute directly — it has {digits} decimal digits.");
}
