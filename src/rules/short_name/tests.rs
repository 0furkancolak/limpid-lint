use crate::rules::Rule;
use crate::rules::test_support::{reported_lines, reported_lines_with_max};

const DEFAULT_MAX: usize = 15;

/// Puts `last` on the given line, with other statements in between.
fn with_distance(first: &str, last: &str, lines: usize) -> String {
    format!("{first}{}{last}", "\nother();".repeat(lines - 2) + "\n")
}

#[test]
fn reports_one_letter_names_that_live_long() {
    let cases = [
        ("fn a(n: usize) {", "b(n); }"),
        ("impl A { fn a(&self, n: usize) {", "b(n); } }"),
        ("fn a() { let n = b();", "c(n); }"),
        ("fn a() { let (n, longer) = b();", "c!(n); }"),
        ("fn a() { for i in b {", "c[i]; } }"),
        ("fn a() { if let Some(v) = b {", "c(v); } }"),
        ("fn a() { while let Some(v) = b && c {", "c(v); } }"),
        ("fn a() { match b { Some(v) => {", "c(v); } } }"),
        ("fn a() { b(|x| {", "c(x); }); }"),
    ];
    for (first, last) in cases {
        let text = with_distance(first, last, DEFAULT_MAX + 1);
        assert_eq!(reported_lines(Rule::ShortName, &text), [1], "missed: {first}");
        let text = with_distance(first, last, DEFAULT_MAX);
        assert!(reported_lines(Rule::ShortName, &text).is_empty(), "wrongly reported: {first}");
    }
}

#[test]
fn leaves_longer_names_and_early_last_uses_alone() {
    let cases = [
        ("fn a(id: usize) {", "b(id); }"),
        ("fn a(n: usize) { b(n);", "c(); }"),
        ("fn a() { let _ = b();", "c(); }"),
        ("fn a<T>(value: T) {", "b::<T>(value); }"),
        ("fn a() { match b { N => {", "c(N); } } }"),
    ];
    for (first, last) in cases {
        let text = with_distance(first, last, 100);
        assert!(reported_lines(Rule::ShortName, &text).is_empty(), "wrongly reported: {first}");
    }
}

#[test]
fn the_threshold_counts_lines() {
    let text = "fn a(n: u8) {\nb(n);\n}\nfn c(n: u8) {\nb();\nb(n);\n}";
    assert_eq!(reported_lines_with_max(Rule::ShortName, text, 2), [4]);
}
