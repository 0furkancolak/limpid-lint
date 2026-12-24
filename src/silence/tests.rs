use super::*;
use crate::source;

/// Lines still reported by `positional-bool` after the comments are applied.
fn remaining_lines(text: &str) -> Vec<usize> {
    let parsed = source::parse(text).unwrap();
    let silences = Silences::collect(&parsed).unwrap();
    let findings = Rule::PositionalBool.check(&parsed.ast, Rule::PositionalBool.default_max());
    findings.iter().filter(|finding| !silences.covers(finding)).map(|finding| finding.start.line).collect()
}

fn collect_error(text: &str) -> String {
    let parsed = source::parse(text).unwrap();
    match Silences::collect(&parsed) {
        Ok(_) => panic!("accepted: {text}"),
        Err(error) => error,
    }
}

#[test]
fn a_comment_above_covers_exactly_one_item() {
    let text = "
// readable-rust: allow(positional-bool)
#[inline]
fn silenced() {
    draw(true);
}
fn reported() {
    draw(true);
}
";
    assert_eq!(remaining_lines(text), [8]);
}

#[test]
fn a_comment_above_covers_a_whole_statement() {
    let text = "fn a() {
    // Fixed by the wire format.
    // readable-rust: allow(magic-index, positional-bool) see the protocol description
    draw(
        true,
    );
    draw(true);
}";
    assert_eq!(remaining_lines(text), [7]);
}

#[test]
fn a_comment_above_covers_one_method_match_arm_or_field() {
    let method = "impl A {
    // readable-rust: allow(positional-bool)
    fn a() {
        draw(true);
    }
    fn b() { draw(true); }
}";
    assert_eq!(remaining_lines(method), [6]);

    let arm = "fn a() { match b {
    // readable-rust: allow(positional-bool)
    1 => {
        draw(true)
    }
    _ => draw(true),
} }";
    assert_eq!(remaining_lines(arm), [6]);

    let field = "fn a() { A {
    // readable-rust: allow(positional-bool)
    b:
        draw(true),
    c: draw(true),
}; }";
    assert_eq!(remaining_lines(field), [5]);
}

#[test]
fn a_comment_behind_code_covers_that_line_only() {
    let text = "fn a() {
    draw(true); // readable-rust: allow(positional-bool)
    draw(true);
}";
    assert_eq!(remaining_lines(text), [3]);
}

#[test]
fn a_comment_behind_the_last_token_works() {
    assert!(remaining_lines("fn a() { draw(true); } // readable-rust: allow(positional-bool)").is_empty());
}

#[test]
fn another_rule_name_does_not_silence() {
    assert_eq!(remaining_lines("fn a() {\n// readable-rust: allow(magic-index)\ndraw(true); }"), [3]);
}

#[test]
fn non_ascii_text_and_windows_line_endings_do_not_shift_the_comment() {
    let text = "fn a() {\r\nlet ş = \"çğı\"; // öü\r\n// readable-rust: allow(positional-bool)\r\ndraw(true);\r\ndraw(true); }";
    assert_eq!(remaining_lines(text), [5]);
}

#[test]
fn text_in_strings_and_doc_comments_is_not_an_instruction() {
    let text = "/// readable-rust: allow(nonsense)
fn a() {
    let text = \"
// readable-rust: allow(positional-bool)
\"; draw(true);
}";
    assert_eq!(remaining_lines(text), [5]);
}

#[test]
fn mistakes_in_a_comment_are_errors() {
    let unknown = collect_error("\n// readable-rust: allow(positional-bol)\nfn a() {}");
    assert!(unknown.starts_with("line 2:") && unknown.contains("positional-bol"), "{unknown}");

    for instruction in ["allow", "allow()", "allow(positional-bool", "deny(positional-bool)"] {
        collect_error(&format!("// readable-rust: {instruction}\nfn a() {{}}"));
    }
}
