use crate::rules::Rule;
use crate::rules::test_support::{reported_lines, reported_lines_with_max};

const DEFAULT_MAX: usize = 50;

/// A module whose `mod` line, body and closing brace take exactly `lines` lines.
fn module(attribute: &str, lines: usize) -> String {
    let body = "const A: u8 = 0;\n".repeat(lines - 2);
    format!("{attribute}\nmod tests {{\n{body}}}\n")
}

#[test]
fn reports_long_inline_test_modules() {
    for attribute in ["#[cfg(test)]", "#[cfg(all(test, unix))]"] {
        let text = module(attribute, DEFAULT_MAX + 1);
        assert_eq!(reported_lines(Rule::LargeTestModule, &text), [2], "missed: {attribute}");
    }
}

#[test]
fn reports_a_test_module_inside_another_module() {
    let text = format!("mod outer {{\n{}}}\n", module("#[cfg(test)]", DEFAULT_MAX + 1));
    assert_eq!(reported_lines(Rule::LargeTestModule, &text), [3]);
}

#[test]
fn leaves_short_and_separate_test_modules_alone() {
    let short = module("#[cfg(test)]", DEFAULT_MAX);
    for text in [short.as_str(), "#[cfg(test)]\nmod tests;\n"] {
        assert!(reported_lines(Rule::LargeTestModule, text).is_empty());
    }
}

#[test]
fn leaves_long_modules_without_tests_alone() {
    for attribute in ["", "#[cfg(unix)]", "#[cfg(not(test))]", "#[cfg(any(test, unix))]"] {
        let text = module(attribute, DEFAULT_MAX + 1);
        assert!(reported_lines(Rule::LargeTestModule, &text).is_empty(), "wrongly reported: {attribute}");
    }
}

#[test]
fn the_threshold_counts_lines() {
    let text = module("#[cfg(test)]", 10);
    assert_eq!(reported_lines_with_max(Rule::LargeTestModule, &text, 9), [2]);
    assert!(reported_lines_with_max(Rule::LargeTestModule, &text, 10).is_empty());
}
