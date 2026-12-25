use crate::rules::Rule;
use crate::rules::test_support::{reported_lines, reported_lines_with_max};

#[test]
fn reports_negative_bool_names() {
    let reported = [
        "struct A { is_not_ready: bool }",
        "struct A { no_color: bool }",
        "enum A { B { not_found: bool } }",
        "fn has_no_items() -> bool { true }",
        "fn a(cannot_fail: bool) {}",
        "trait A { fn is_not_empty(&self) -> bool; }",
        "impl A { fn is_not_empty(&self) -> bool { true } }",
        "const IS_NOT_SAFE: bool = true;",
        "fn a() { let is_not_ready = b(); }",
        "fn a() { let never_ran: bool = b(); }",
        "impl A for B { fn a() { let is_not_ready = b(); } }",
    ];
    for text in reported {
        assert_eq!(reported_lines(Rule::NegatedName, text), [1], "missed: {text}");
    }
}

#[test]
fn leaves_positive_names_and_other_types_alone() {
    let accepted = [
        "struct A { is_ready: bool, notes: bool, node: bool }",
        "struct A { non_exhaustive: bool }",
        "struct A { not_found: usize }",
        "fn no_items() -> usize { 0 }",
        "fn a(no_color: Option<bool>) {}",
        "fn a() { let not_found = b(); }",
        "fn a() { let is_ready = !b(); }",
        "impl A for B { fn is_not_empty(&self) -> bool { true } }",
    ];
    for text in accepted {
        assert!(reported_lines(Rule::NegatedName, text).is_empty(), "wrongly reported: {text}");
    }
}

#[test]
fn the_threshold_counts_negative_words() {
    let text = "struct A { is_not_ready: bool,\nis_not_never_ready: bool }";
    assert_eq!(reported_lines_with_max(Rule::NegatedName, text, 1), [2]);
}
