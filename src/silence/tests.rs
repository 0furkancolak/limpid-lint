use super::*;
use crate::rules::RuleOptions;
use crate::source;

/// Lines still reported by `positional-bool` after the comments are applied.
fn remaining_lines(text: &str) -> Vec<usize> {
    let parsed = source::parse(text).unwrap();
    let silences = Silences::collect(&parsed).unwrap();
    let options = RuleOptions { max: Rule::PositionalBool.default_max(), allowed_starts: Vec::new() };
    let findings = Rule::PositionalBool.check(&parsed.ast, &options);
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
// limpid-lint: allow(positional-bool)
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
    // limpid-lint: allow(magic-index, positional-bool) see the protocol description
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
    // limpid-lint: allow(positional-bool)
    fn a() {
        draw(true);
    }
    fn b() { draw(true); }
}";
    assert_eq!(remaining_lines(method), [6]);

    let arm = "fn a() { match b {
    // limpid-lint: allow(positional-bool)
    1 => {
        draw(true)
    }
    _ => draw(true),
} }";
    assert_eq!(remaining_lines(arm), [6]);

    let field = "fn a() { A {
    // limpid-lint: allow(positional-bool)
    b:
        draw(true),
    c: draw(true),
}; }";
    assert_eq!(remaining_lines(field), [5]);
}

#[test]
fn a_comment_behind_code_covers_that_line_only() {
    let text = "fn a() {
    draw(true); // limpid-lint: allow(positional-bool)
    draw(true);
}";
    assert_eq!(remaining_lines(text), [3]);
}

#[test]
fn a_comment_behind_the_last_token_works() {
    assert!(remaining_lines("fn a() { draw(true); } // limpid-lint: allow(positional-bool)").is_empty());
}

#[test]
fn another_rule_name_does_not_silence() {
    assert_eq!(remaining_lines("fn a() {\n// limpid-lint: allow(magic-index)\ndraw(true); }"), [3]);
}

#[test]
fn non_ascii_text_and_windows_line_endings_do_not_shift_the_comment() {
    let text = "fn a() {\r\nlet ş = \"çğı\"; // öü\r\n// limpid-lint: allow(positional-bool)\r\ndraw(true);\r\ndraw(true); }";
    assert_eq!(remaining_lines(text), [5]);
}

#[test]
fn text_in_strings_and_doc_comments_is_not_an_instruction() {
    let text = "/// limpid-lint: allow(nonsense)
fn a() {
    let text = \"
// limpid-lint: allow(positional-bool)
\"; draw(true);
}";
    assert_eq!(remaining_lines(text), [5]);
}

#[test]
fn a_comment_above_covers_a_whole_macro_argument() {
    let text = "fn a() { vec![
    // limpid-lint: allow(positional-bool)
    draw(
        3,
        true,
    ),
    draw(3, true),
]; }";
    assert_eq!(remaining_lines(text), [7]);
}

#[test]
fn text_in_block_comments_is_not_an_instruction() {
    let text = "fn a() {
    /* outer /* inner */ ğ
    // limpid-lint: allow(positional-bool)
    // limpid-lint: allow(nonsense)
    */
    draw(3, true);
}";
    assert_eq!(remaining_lines(text), [6]);
}

#[test]
fn a_comment_next_to_a_block_comment_still_works() {
    let behind = "fn a() {\ndraw(true); /* a */ // limpid-lint: allow(positional-bool)\ndraw(true); }";
    assert_eq!(remaining_lines(behind), [3]);

    let above = "fn a() { /* a\n*/ // limpid-lint: allow(positional-bool)\ndraw(true); }";
    assert!(remaining_lines(above).is_empty());
}

#[test]
fn unknown_rules_are_errors_wherever_the_comment_stands() {
    let mistake = "// limpid-lint: allow(nonsense)";
    let cases = [
        (format!("fn a() {{}}\n\n{mistake}\n"), "line 3:"),
        (format!("fn a() {{}} /* a */ {mistake}"), "line 1:"),
        (format!("fn a() {{}} /* a\n*/ {mistake}"), "line 2:"),
        (mistake.to_owned(), "line 1:"),
        (format!("\n{mistake}"), "line 2:"),
    ];
    for (text, line) in cases {
        let error = collect_error(&text);
        assert!(error.starts_with(line), "{error} for: {text}");
    }
}

#[test]
fn mistakes_in_a_comment_are_errors() {
    let unknown = collect_error("\n// limpid-lint: allow(positional-bol)\nfn a() {}");
    assert!(unknown.starts_with("line 2:") && unknown.contains("positional-bol"), "{unknown}");

    for instruction in ["allow", "allow()", "allow(positional-bool", "deny(positional-bool)"] {
        collect_error(&format!("// limpid-lint: {instruction}\nfn a() {{}}"));
    }
}
