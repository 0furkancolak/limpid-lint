use crate::rules::Rule;
use crate::rules::test_support::{
    assert_all_reported, assert_none_reported, in_function, reported_lines_with_max,
};

#[test]
fn reports_long_conditions() {
    assert_all_reported(
        Rule::LongCondition,
        &[
            "if a && b && c && d && e {}",
            "while a || b && c || d || e {}",
            "let x = a && (b || !(c && d)) && e;",
            "assert!(a && b && c && d && e);",
            "if let Some(x) = a && b && c && d && e {}",
            "x.filter(|y| a && b && c && d && y);",
        ],
    );
}

#[test]
fn leaves_short_and_separate_conditions_alone() {
    assert_none_reported(
        Rule::LongCondition,
        &[
            "if a && b && c && d {}",
            "let x = a & b & c & d & e & f;",
            "let x = a + b + c + d + e + f;",
            "if a && b(c && d && e) && f {}",
            "let first = a && b && c; let second = d && e && f;",
        ],
    );
}

#[test]
fn the_threshold_counts_operators() {
    let text = in_function(&["if a && b {}", "if a && b && c {}"]);
    assert_eq!(reported_lines_with_max(Rule::LongCondition, &text, 1), [2]);
}
