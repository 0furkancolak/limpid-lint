//! `level`, and rules that only run when a project asks for them.

use crate::workspace::{CLEAN, FAILED, FINDINGS, run, stderr, stdout, workspace, write};

#[test]
fn warnings_are_shown_but_do_not_fail_the_run() {
    let directory = workspace("levels");
    write(&directory, "a.rs", "fn a() { b.2; }\n");
    write(&directory, "limpid-lint.toml", "[rules.magic-index]\nlevel = \"warn\"\n");

    let output = run(&directory, &[]);
    assert_eq!(output.status.code(), Some(CLEAN));
    assert!(stdout(&output).starts_with("a.rs:1:12: warning: magic-index: "), "{}", stdout(&output));
    assert!(stderr(&output).contains("1 of the findings are warnings"), "{}", stderr(&output));
    assert!(stdout(&run(&directory, &["--format", "github"])).starts_with("::notice file=a.rs"));
    assert!(stdout(&run(&directory, &["--format", "json"])).contains("\"level\": \"warn\""));

    write(&directory, "b.rs", "fn a() { draw(1, true); }\n");
    assert_eq!(run(&directory, &[]).status.code(), Some(FINDINGS));

    write(&directory, "c.rs", "fn a( {\n");
    assert_eq!(run(&directory, &[]).status.code(), Some(FAILED));
}

#[test]
fn later_rules_are_silent_until_the_settings_name_them() {
    let directory = workspace("on_request");
    write(&directory, "a.rs", "struct A { is_not_ready: bool }\n// let a = b(1);\n");
    assert_eq!(run(&directory, &[]).status.code(), Some(CLEAN));

    write(&directory, "limpid-lint.toml", "[rules.negated-name]\n[rules.commented-out-code]\n");
    let output = run(&directory, &[]);
    assert_eq!(output.status.code(), Some(FINDINGS));
    assert_eq!(stdout(&output).lines().count(), 2, "{}", stdout(&output));
}
