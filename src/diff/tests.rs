use super::*;

fn lines(changes: impl IntoIterator<Item = (&'static str, Change)>) -> Vec<Line<'static>> {
    changes.into_iter().map(|(old, change)| Line { old, change }).collect()
}

fn diff(lines: &[Line<'_>]) -> String {
    let mut output = Vec::new();
    write(&mut output, Path::new("a.rs"), lines).unwrap();
    String::from_utf8(output).unwrap()
}

#[test]
fn distant_changes_get_their_own_hunk() {
    let mut all: Vec<_> = (0..20).map(|_| ("x\n", Change::Keep)).collect();
    all[0].1 = Change::Delete;
    all[15].1 = Change::Replace("y\n".to_owned());
    let expected = "--- a/a.rs\n+++ b/a.rs
@@ -1,4 +1,3 @@
-x
 x
 x
 x
@@ -13,7 +12,7 @@
 x
 x
 x
-x
+y
 x
 x
 x
";
    assert_eq!(diff(&lines(all)), expected);
}

#[test]
fn an_emptied_file_and_a_missing_line_break_are_marked() {
    let text = diff(&lines([("x", Change::Delete)]));
    assert!(text.ends_with("@@ -1,1 +0,0 @@\n-x\n\\ No newline at end of file\n"), "{text}");
}
