//! `--diff` and `--fix`.

use std::fs;
use std::path::Path;

use crate::workspace::{CLEAN, FINDINGS, git, run, stderr, stdout, workspace, write};

const BEFORE: &str = "fn a() {
    // limpid-lint: allow(magic-index)
    b();
    c.2; // limpid-lint: allow(positional-bool, magic-index) wire format
}
";
const AFTER: &str = "fn a() {
    b();
    c.2; // limpid-lint: allow(magic-index) wire format
}
";

fn read(directory: &Path, name: &str) -> String {
    fs::read_to_string(directory.join(name)).unwrap()
}

#[test]
fn diff_only_shows_what_fix_then_does() {
    let directory = workspace("fix");
    git(&directory, &["init", "-q"]);
    write(&directory, "src/a.rs", BEFORE);
    write(&directory, "clean.rs", "fn a() {}\n");

    let diff = run(&directory, &["--diff"]);
    assert_eq!(diff.status.code(), Some(FINDINGS));
    assert_eq!(read(&directory, "src/a.rs"), BEFORE);
    assert!(stderr(&diff).contains("1 files would change"), "{}", stderr(&diff));

    write(&directory, "fix.patch", stdout(&diff));
    git(&directory, &["apply", "fix.patch"]);
    assert_eq!(read(&directory, "src/a.rs"), AFTER);

    write(&directory, "src/a.rs", BEFORE);
    let fixed = run(&directory, &["--fix"]);
    assert_eq!(fixed.status.code(), Some(CLEAN), "{}{}", stdout(&fixed), stderr(&fixed));
    assert_eq!(read(&directory, "src/a.rs"), AFTER);
    assert_eq!(run(&directory, &["--diff"]).status.code(), Some(CLEAN));
}

#[test]
fn fix_reports_what_it_cannot_fix() {
    let directory = workspace("fix_remaining");
    write(&directory, "a.rs", "fn a() { b.2; }\n");
    let output = run(&directory, &["--fix"]);
    assert!(stdout(&output).starts_with("a.rs:1:12: magic-index"));
    assert_eq!(output.status.code(), Some(FINDINGS));
    assert_eq!(read(&directory, "a.rs"), "fn a() { b.2; }\n");
}

#[test]
fn a_rule_that_is_switched_off_or_a_files_exclusion_is_respected() {
    let directory = workspace("fix_settings");
    let settings =
        "exclude = [\"kept.rs\"]\n[[overrides]]\npaths = [\"off.rs\"]\nrules.unused-allow.enabled = false\n";
    write(&directory, "limpid-lint.toml", settings);
    write(&directory, "kept.rs", BEFORE);
    write(&directory, "off.rs", BEFORE);
    run(&directory, &["--fix"]);
    assert_eq!(read(&directory, "kept.rs"), BEFORE);
    assert_eq!(read(&directory, "off.rs"), BEFORE);
}

#[cfg(unix)]
#[test]
fn fix_keeps_the_permissions_and_leaves_no_other_file() {
    use std::os::unix::fs::PermissionsExt;
    let directory = workspace("fix_permissions");
    write(&directory, "a.rs", BEFORE);
    let path = directory.join("a.rs");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o750)).unwrap();
    run(&directory, &["--fix"]);
    assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o750);
    assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);
}
