use crate::rules::Rule;
use crate::rules::test_support::{reported_lines, reported_lines_with_max};

/// A match whose first arm has a body of exactly `lines` lines.
fn match_with_arm(lines: usize) -> String {
    let body = "step();\n".repeat(lines - 2);
    format!("fn a() {{ match b {{\nSome(1) => {{\n{body}}}\n_ => {{}} }} }}")
}

#[test]
fn reports_long_arms() {
    assert_eq!(reported_lines(Rule::LongMatchArm, &match_with_arm(21)), [2]);
}

#[test]
fn leaves_short_arms_and_long_matches_alone() {
    assert!(reported_lines(Rule::LongMatchArm, &match_with_arm(20)).is_empty());
    let many_arms = format!("fn a() {{ match b {{\n{}_ => {{}} }} }}", "1 => c(),\n".repeat(100));
    assert!(reported_lines(Rule::LongMatchArm, &many_arms).is_empty());
}

#[test]
fn the_threshold_counts_lines_of_the_body() {
    assert_eq!(reported_lines_with_max(Rule::LongMatchArm, &match_with_arm(5), 4), [2]);
    assert!(reported_lines_with_max(Rule::LongMatchArm, &match_with_arm(5), 5).is_empty());
}
