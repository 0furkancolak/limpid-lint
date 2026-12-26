//! `--baseline` and `--write-baseline`: old findings are accepted, new ones are not.

use std::fs;

use crate::workspace::{
    CLEAN, FAILED, FINDINGS, git, reported_files, run, shown, stderr, stdout, workspace, write,
};

#[test]
fn only_new_findings_are_reported() {
    let directory = workspace("baseline");
    write(&directory, "src/a.rs", "fn a() {\n    b.2;\n}\n");
    let written = run(&directory, &["--write-baseline", "known.json"]);
    assert_eq!(written.status.code(), Some(CLEAN), "{}", stderr(&written));
    assert_eq!(run(&directory, &[]).status.code(), Some(FINDINGS));
    // The file is shared between systems, so its paths look the same everywhere.
    let accepted = fs::read_to_string(directory.join("known.json")).unwrap();
    assert!(accepted.contains("\"src/a.rs\""), "{accepted}");

    // The known finding moves down, and a new one appears.
    write(&directory, "src/a.rs", "fn new() {\n    c.3;\n}\nfn a() {\n    b.2;\n}\n");
    let output = run(&directory, &["--baseline", "known.json"]);
    assert!(stdout(&output).starts_with(&shown("src/a.rs:2:7: magic-index")), "{}", stdout(&output));
    assert_eq!(stdout(&output).lines().count(), 1);
    assert!(stderr(&output).contains("1 known findings hidden"), "{}", stderr(&output));
    assert_eq!(output.status.code(), Some(FINDINGS));

    write(&directory, "src/a.rs", "fn a() {}\n");
    let output = run(&directory.join("src"), &["--baseline=../known.json"]);
    assert_eq!(output.status.code(), Some(CLEAN));
    assert!(stderr(&output).contains("1 findings in the baseline are solved"), "{}", stderr(&output));
}

#[test]
fn a_baseline_works_together_with_staged_files() {
    let directory = workspace("baseline_changed");
    git(&directory, &["init", "-q"]);
    write(&directory, "a.rs", "fn a() { b.2; }\n");
    run(&directory, &["--write-baseline", "known.json"]);
    write(&directory, "new.rs", "fn a() { b.2; }\n");
    git(&directory, &["add", "-A"]);
    assert_eq!(reported_files(&run(&directory, &["--changed", "--baseline", "known.json"])), ["new.rs"]);
}

#[test]
fn a_missing_or_foreign_file_is_an_error_and_is_not_replaced() {
    let directory = workspace("baseline_errors");
    write(&directory, "a.rs", "fn a() {}\n");
    assert_eq!(run(&directory, &["--baseline", "missing.json"]).status.code(), Some(FAILED));
    assert_eq!(run(&directory, &["--write-baseline", "a.rs"]).status.code(), Some(FAILED));
    assert_eq!(fs::read_to_string(directory.join("a.rs")).unwrap(), "fn a() {}\n");
}

#[test]
fn an_incomplete_baseline_is_not_written() {
    let directory = workspace("baseline_incomplete");
    write(&directory, "broken.rs", "fn a( {\n");
    let output = run(&directory, &["--write-baseline", "known.json"]);
    assert_eq!(output.status.code(), Some(FAILED));
    assert!(!directory.join("known.json").exists());
}
