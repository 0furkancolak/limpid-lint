use super::*;
use crate::source;

#[test]
fn comments_have_their_position_and_text() {
    let text = "// ğ first\nfn a() { /* x\n// no */ // yes\n \"// no\"; } // last";
    let parsed = source::parse(text).unwrap();
    let comments = line_comments(&parsed);

    let found: Vec<_> = comments.iter().map(|it| (it.start.line, it.start.column, it.text)).collect();
    assert_eq!(found, [(1, 0, "// ğ first"), (3, 9, "// yes"), (4, 12, "// last")]);
    for comment in &comments {
        assert!(text[comment.offset..].starts_with(comment.text));
    }
    let placements: Vec<_> = comments.iter().map(|comment| comment.placement).collect();
    assert_eq!(placements, [Placement::OwnLine, Placement::OwnLine, Placement::BehindCode]);
}

#[test]
fn doc_comments_are_not_found() {
    let parsed = source::parse("//! a\n/// b\nfn c() {}\n").unwrap();
    assert!(line_comments(&parsed).is_empty());
}
