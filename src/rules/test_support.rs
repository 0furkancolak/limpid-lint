//! Runs one rule with its default threshold on a piece of source text.

use super::{Rule, RuleOptions};
use crate::source;

pub fn reported_lines(rule: Rule, text: &str) -> Vec<usize> {
    reported_lines_with_max(rule, text, rule.default_max())
}

pub fn reported_lines_with_max(rule: Rule, text: &str, max: usize) -> Vec<usize> {
    let parsed = source::parse(text).unwrap();
    let options = RuleOptions { max, allowed_starts: Vec::new() };
    rule.check(&parsed.ast, &options).iter().map(|finding| finding.start.line).collect()
}

/// Wraps each statement in a function, one statement per line, starting at line 1.
pub fn in_function(statements: &[&str]) -> String {
    format!("fn sample() {{ {} }}", statements.join("\n"))
}

pub fn assert_all_reported(rule: Rule, statements: &[&str]) {
    for statement in statements {
        assert_eq!(reported_lines(rule, &in_function(&[statement])), [1], "missed: {statement}");
    }
}

pub fn assert_none_reported(rule: Rule, statements: &[&str]) {
    for statement in statements {
        assert!(reported_lines(rule, &in_function(&[statement])).is_empty(), "wrongly reported: {statement}");
    }
}
