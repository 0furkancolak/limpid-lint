use crate::rules::Rule;
use crate::rules::test_support::{reported_lines, reported_lines_with_max};

#[test]
fn reports_large_tuples() {
    let reported = [
        "fn a() -> (u8, u8, u8, u8) { b() }",
        "fn a() -> Result<(u8, u8, u8, u8), Error> { b() }",
        "fn a() -> Vec<(u8, (u8, u8, u8, u8))> { b() }",
        "impl A { fn a() -> (u8, u8, u8, u8) { b() } }",
        "trait A { fn a() -> (u8, u8, u8, u8); }",
    ];
    for text in reported {
        assert_eq!(reported_lines(Rule::LargeTupleReturn, text), [1], "missed: {text}");
    }
}

#[test]
fn leaves_small_tuples_and_other_places_alone() {
    let accepted = [
        "fn a() -> (u8, u8, u8) { b() }",
        "fn a() -> [u8; 4] { b() }",
        "fn a() {}",
        "fn a(b: (u8, u8, u8, u8)) {}",
        "fn a() -> fn(u8) -> (u8, u8, u8, u8) { b }",
        "fn a() -> impl Fn((u8, u8, u8, u8)) { b }",
        "impl A for B { fn a() -> (u8, u8, u8, u8) { b() } }",
        "struct A(u8, u8, u8, u8);",
    ];
    for text in accepted {
        assert!(reported_lines(Rule::LargeTupleReturn, text).is_empty(), "wrongly reported: {text}");
    }
}

#[test]
fn the_threshold_counts_values() {
    let text = "fn a() -> (u8, u8) { b() }\nfn b() -> (u8, u8, u8) { c() }";
    assert_eq!(reported_lines_with_max(Rule::LargeTupleReturn, text, 2), [2]);
}
