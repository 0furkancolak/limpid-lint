use crate::rules::Rule;
use crate::rules::test_support::{reported_lines, reported_lines_with_max};

#[test]
fn reports_code_in_comments() {
    let reported = [
        "// let a = b(1);",
        "// println!(\"{a}\");",
        "// self.count += 1;",
        "// use std::fmt;",
        "//return Ok(a);",
        "// if a {\n//     b();\n// }",
        "// fn a() -> u8 {\n//     1\n// }",
        "fn a() {} // a();",
    ];
    for text in reported {
        assert_eq!(reported_lines(Rule::CommentedOutCode, text), [1], "missed: {text}");
    }
}

#[test]
fn reports_the_line_where_the_code_starts() {
    let text = "// The old way:\n// let a = b(1);\n// It was slow.";
    assert_eq!(reported_lines(Rule::CommentedOutCode, text), [2]);
}

#[test]
fn leaves_explanations_alone() {
    let accepted = [
        "// Waits until the server has answered.",
        "// done;",
        "// TODO",
        "// a, b and c; see below",
        "// SAFETY: the pointer is valid.",
        "// if the file is missing",
        "// x = 1",
        "// ```\n// let a = b(1);\n// ```",
        "// https://example.com/a?b=c;",
        "/// let a = b(1);\nfn a() {}",
        "fn a() { b(\"// let a = 1;\"); }",
        "// limpid-lint: allow(magic-index)\nfn a() {}",
        "// limpid-lint: allow(magic-index);\n// text",
    ];
    for text in accepted {
        assert!(reported_lines(Rule::CommentedOutCode, text).is_empty(), "wrongly reported: {text}");
    }
}

#[test]
fn deeply_nested_text_in_a_comment_does_not_crash() {
    let text = format!("// let a = {}b;", "!".repeat(100_000));
    assert!(reported_lines(Rule::CommentedOutCode, &text).is_empty());
}

#[test]
fn the_threshold_counts_lines_of_code_in_one_block() {
    let text = "// a();\nfn b() {}\n// a();\n// c();";
    assert_eq!(reported_lines_with_max(Rule::CommentedOutCode, text, 1), [3]);
}
