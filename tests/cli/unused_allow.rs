//! Silencing comments that silence nothing.

use crate::workspace::{CLEAN, FINDINGS, run, stdout, workspace, write};

#[test]
fn comments_without_effect_are_reported() {
    let directory = workspace("unused_allow");
    let text = "// limpid-lint: allow(magic-index, positional-bool)
fn a() { b.2; }
fn c() {} // limpid-lint: allow(magic-index)
// limpid-lint: allow(magic-index)
";
    write(&directory, "a.rs", text);

    let output = run(&directory, &[]);

    assert_eq!(output.status.code(), Some(FINDINGS));
    let report = stdout(&output);
    let lines: Vec<&str> = report.lines().collect();
    let [partly, behind, last] = lines[..] else { panic!("{report}") };
    assert!(partly.starts_with("a.rs:1:1: unused-allow: ") && partly.contains("positional-bool"), "{partly}");
    assert!(!partly.contains("magic-index"), "{partly}");
    assert!(behind.starts_with("a.rs:3:11: unused-allow: "), "{behind}");
    assert!(last.starts_with("a.rs:4:1: unused-allow: "), "{last}");
}

#[test]
fn the_report_can_be_switched_off_or_silenced() {
    let directory = workspace("unused_allow_off");
    write(
        &directory,
        "a.rs",
        "// limpid-lint: allow(magic-index, unused-allow) only on some platforms\nfn a() {}\n",
    );
    assert_eq!(run(&directory, &[]).status.code(), Some(CLEAN));

    write(&directory, "a.rs", "// limpid-lint: allow(magic-index)\nfn a() {}\n");
    write(&directory, "limpid-lint.toml", "[rules.unused-allow]\nenabled = false\n");
    assert_eq!(run(&directory, &[]).status.code(), Some(CLEAN));
}

#[test]
fn comments_for_a_rule_that_is_switched_off_are_not_judged() {
    let directory = workspace("unused_allow_rule_off");
    write(&directory, "a.rs", "// limpid-lint: allow(magic-index)\nfn a() { b.2; }\n");
    write(&directory, "limpid-lint.toml", "[rules.magic-index]\nenabled = false\n");
    assert_eq!(run(&directory, &[]).status.code(), Some(CLEAN));
}
