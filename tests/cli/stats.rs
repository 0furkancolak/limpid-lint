//! `--stats`: numbers instead of single findings.

use crate::workspace::{CLEAN, FINDINGS, run, stdout, workspace, write};

#[test]
fn counts_findings_per_rule_and_per_file() {
    let directory = workspace("stats");
    write(&directory, "a.rs", "fn a() { b.2; draw(1, true); }\n");
    write(&directory, "b.rs", "fn a() { b.2; b.3; b.4; }\n");
    let output = run(&directory, &["--stats"]);
    let expected = "\
Findings by rule:
      4  magic-index
      1  positional-bool

Findings by file:
      3  b.rs
      2  a.rs
";
    assert_eq!(stdout(&output), expected);
    assert_eq!(output.status.code(), Some(FINDINGS));
}

#[test]
fn a_long_list_of_files_is_cut_and_a_clean_project_prints_nothing() {
    let directory = workspace("stats_many");
    assert_eq!(run(&directory, &["--stats"]).status.code(), Some(CLEAN));
    assert_eq!(stdout(&run(&directory, &["--stats"])), "");
    for number in 0..23 {
        write(&directory, &format!("{number}.rs"), "fn a() { b.2; }\n");
    }
    assert!(stdout(&run(&directory, &["--stats"])).ends_with("and 3 more files\n"));
}
