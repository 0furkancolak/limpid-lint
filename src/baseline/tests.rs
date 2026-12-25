use proc_macro2::LineColumn;

use super::*;
use crate::config::Level;
use crate::finding::Finding;
use crate::rules::Rule;

fn finding(line: usize, code: &str) -> ReportedFinding {
    let start = LineColumn { line, column: 0 };
    let finding = Finding { rule: Rule::MagicIndex, start, end: start, message: String::new() };
    ReportedFinding::new(PathBuf::from("a.rs"), finding, Level::Error, code)
}

#[test]
fn known_findings_are_hidden_as_often_as_they_were_accepted() {
    let mut baseline = Baseline::empty(Path::new("baseline.json")).unwrap();
    let file = baseline.root.join("src/a.rs");
    baseline.add(&file, &[finding(3, "b.2;"), finding(4, "b.2;"), finding(9, "c.4;")]);

    // Moved and indented differently, one copy more than before, and one solved.
    let mut findings = vec![finding(7, "    b.2;"), finding(8, "b.2;"), finding(20, "b.2;")];
    assert_eq!(baseline.hide_known(&file, &mut findings), 2);
    assert_eq!(findings.len(), 1);
    assert_eq!(baseline.count_solved(), 1);
}

#[test]
fn the_same_line_in_another_file_is_new() {
    let mut baseline = Baseline::empty(Path::new("baseline.json")).unwrap();
    let root = baseline.root.clone();
    baseline.add(&root.join("a.rs"), &[finding(1, "b.2;")]);
    let mut findings = vec![finding(1, "b.2;")];
    assert_eq!(baseline.hide_known(&root.join("b.rs"), &mut findings), 0);
    assert_eq!(baseline.count_solved(), 0, "a.rs was not checked");
}

#[test]
fn files_from_other_versions_or_programs_are_refused() {
    assert!(parse(r#"{"version": 1, "findings": []}"#).is_ok());
    for text in [r#"{"version": 2, "findings": []}"#, r#"{"findings": []}"#, "[]", ""] {
        assert!(parse(text).is_err(), "accepted: {text}");
    }
}
