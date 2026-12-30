//! Golden test for the CLI binary: the table must print every row and finish.

use std::process::Command;

const GOLDEN: &str = include_str!("golden_stdout.txt");

#[test]
fn binary_table_matches_golden_stdout() {
    let output = Command::new(env!("CARGO_BIN_EXE_ackermann_function"))
        .output()
        .expect("run ackermann_function binary");
    assert!(
        output.status.success(),
        "binary failed: {:?}",
        output.status
    );
    let stdout = String::from_utf8(output.stdout).expect("stdout is UTF-8");
    assert_eq!(stdout, GOLDEN);
    assert!(stdout.contains("   1     1             3  1 digits"));
    assert!(stdout.contains("   4     1         65533  5 digits"));
    assert!(stdout.contains("19729 decimal digits"));
    assert!(output.stderr.is_empty());
}
