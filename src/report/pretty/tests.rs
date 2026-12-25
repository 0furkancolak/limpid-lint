use std::path::PathBuf;

use proc_macro2::LineColumn;

use super::*;
use crate::finding::Finding;
use crate::rules::Rule;

fn shown(line: &str, start: usize, end: LineColumn, colors: Colors) -> String {
    let start = LineColumn { line: 12, column: start };
    let finding = Finding { rule: Rule::MagicIndex, start, end, message: "text".to_owned() };
    let reported = ReportedFinding::new(PathBuf::from("a.rs"), finding, Level::Warn, line);
    let mut output = Vec::new();
    write_finding(&reported, &mut output, colors).unwrap();
    String::from_utf8(output).unwrap()
}

fn end(line: usize, column: usize) -> LineColumn {
    LineColumn { line, column }
}

#[test]
fn shows_the_line_and_marks_the_place() {
    let expected = "\
warning[magic-index]: text
  --> a.rs:12:7
   |
12 | let ş = b[14];
   |       ^^^^^^^
";
    let text = shown("let ş = b[14];", 6, end(12, 13), Colors::Off);
    assert_eq!(text.trim_end(), expected.trim_end());
}

#[test]
fn a_tab_is_as_wide_as_its_replacement() {
    let text = shown("\tb.2;", 3, end(12, 4), Colors::Off);
    assert!(text.contains("12 |     b.2;\n   |       ^\n"), "{text}");
}

#[test]
fn a_finding_over_several_lines_is_marked_to_the_end_of_the_first() {
    let text = shown("if a &&", 3, end(14, 1), Colors::Off);
    assert!(text.contains("   |    ^^^^\n"), "{text}");
}

#[test]
fn source_code_cannot_control_the_terminal() {
    let text = shown("b.2; // \x1b[2J\r", 2, end(12, 3), Colors::Off);
    assert!(!text.contains(['\x1b', '\r']), "{text:?}");
}

#[test]
fn very_long_lines_are_cut() {
    let line = format!("b.2;{}", " x;".repeat(1_000));
    assert!(shown(&line, 2, end(12, 3), Colors::Off).lines().all(|line| line.len() < 200));
    let far_right = shown(&line, 2_000, end(12, 2_001), Colors::Off);
    assert_eq!(far_right.trim_end().lines().count(), 2, "{far_right}");
}

#[test]
fn colors_are_only_used_on_request() {
    assert!(shown("b.2;", 2, end(12, 3), Colors::On).starts_with("\x1b[1;33mwarning[magic-index]\x1b[0m"));
}
