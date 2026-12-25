use super::*;
use crate::rules::{Rule, RuleOptions};
use crate::silence::Silences;

fn fixed(text: &str) -> Option<String> {
    let parsed = source::parse(text).unwrap();
    let silences = Silences::collect(&parsed).unwrap();
    let options = RuleOptions { max: 0, allowed_starts: Vec::new() };
    let mut findings = Rule::MagicIndex.check(&parsed, &options);
    findings.extend(Rule::PositionalBool.check(&parsed, &options));
    let useless = silences.without_effect(&findings, |_| true, 0);
    fix(text, &parsed, &useless).unwrap().map(|lines| new_text(&lines))
}

#[track_caller]
fn assert_fixed(before: &str, after: &str) {
    assert_eq!(fixed(before).as_deref(), Some(after));
    assert_eq!(fixed(after), None, "a second run changes nothing");
}

#[test]
fn a_comment_on_its_own_line_goes_with_the_line() {
    assert_fixed(
        "fn a() {\n    // limpid-lint: allow(magic-index) old\n    b();\n}\n",
        "fn a() {\n    b();\n}\n",
    );
    assert_fixed("fn a() {}\n// limpid-lint: allow(magic-index)", "fn a() {}\n");
}

#[test]
fn a_comment_behind_code_leaves_the_code() {
    assert_fixed("fn a() {} // limpid-lint: allow(magic-index)\n", "fn a() {}\n");
    assert_fixed("/* ğ */ // limpid-lint: allow(magic-index)\r\nfn a() {}\r\n", "/* ğ */\r\nfn a() {}\r\n");
}

#[test]
fn names_that_are_needed_and_the_reason_stay() {
    assert_fixed(
        "fn a() { b.2 } // limpid-lint: allow(positional-bool, magic-index) fixed (see docs)\n",
        "fn a() { b.2 } // limpid-lint: allow(magic-index) fixed (see docs)\n",
    );
}

#[test]
fn a_byte_order_mark_and_a_shebang_do_not_shift_the_change() {
    assert_fixed(
        "\u{feff}#!/usr/bin/env x\n// limpid-lint: allow(magic-index)\nfn a() {}\n",
        "\u{feff}#!/usr/bin/env x\nfn a() {}\n",
    );
}

#[test]
fn everything_else_is_left_alone() {
    for text in [
        "fn a() { b.2 } // limpid-lint: allow(magic-index)\n",
        "// limpid-lint: allow(magic-index, unused-allow)\nfn a() {}\n",
        "fn a() { \"\n// limpid-lint: allow(magic-index)\n\" }\n",
        "fn a() { b.2; draw(1, true) }\n",
    ] {
        assert_eq!(fixed(text), None, "{text}");
    }
}
