//! `limpid-lint init`.

use std::fs;

use crate::workspace::{CLEAN, FAILED, FINDINGS, run, stderr, stdout, workspace, write};

#[test]
fn init_writes_settings_that_turn_on_every_rule_but_never_replaces_a_file() {
    let directory = workspace("init");
    write(&directory, "a.rs", "fn a(is_not_ready: bool) {}\n");
    assert_eq!(run(&directory, &[]).status.code(), Some(CLEAN));

    let output = run(&directory, &["init"]);
    assert_eq!(output.status.code(), Some(CLEAN), "{}", stderr(&output));
    let checked = run(&directory, &[]);
    assert_eq!(checked.status.code(), Some(FINDINGS), "{}", stderr(&checked));
    assert!(stdout(&checked).contains("negated-name"));

    write(&directory, "limpid-lint.toml", "# mine\n");
    assert_eq!(run(&directory, &["init"]).status.code(), Some(FAILED));
    assert_eq!(fs::read_to_string(directory.join("limpid-lint.toml")).unwrap(), "# mine\n");
}
