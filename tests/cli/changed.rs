//! `--changed`: what a pre-commit hook would see.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::workspace::{
    CLEAN, FAILED, FINDINGS, PROGRAM, git, reported_files, run, shown, stderr, stdout, workspace, write,
};

const PROBLEM: &str = "fn a() { b.2; }\n";
const GOOD: &str = "fn a() {}\n";

fn repository(name: &str) -> PathBuf {
    let directory = workspace(name);
    git(&directory, &["init", "-q"]);
    directory
}

fn commit(directory: &Path) {
    git(directory, &["add", "-A"]);
    git(directory, &["commit", "-q", "-m", "state"]);
}

#[test]
fn only_staged_files_are_checked() {
    let directory = repository("changed");
    for name in ["old.rs", "modified.rs", "removed.rs", "unstaged.rs"] {
        write(&directory, name, PROBLEM);
    }
    commit(&directory);
    write(&directory, "modified.rs", format!("{PROBLEM}// more\n"));
    write(&directory, "src/new file.rs", PROBLEM);
    write(&directory, "notes.txt", "b.2");
    std::fs::remove_file(directory.join("removed.rs")).unwrap();
    git(&directory, &["add", "-A"]);
    write(&directory, "unstaged.rs", format!("{PROBLEM}// more\n"));
    write(&directory, "untracked.rs", PROBLEM);

    assert_eq!(reported_files(&run(&directory, &["--changed"])), ["modified.rs", "src/new file.rs"]);
    assert_eq!(reported_files(&run(&directory, &["--changed", "src"])), ["src/new file.rs"]);
    assert_eq!(reported_files(&run(&directory.join("src"), &["--changed"])), ["new file.rs"]);
}

#[test]
fn the_staged_content_counts_not_the_working_copy() {
    let directory = repository("staged_content");
    write(&directory, "bad_in_stage.rs", PROBLEM);
    write(&directory, "good_in_stage.rs", GOOD);
    write(&directory, "gone_from_disk.rs", PROBLEM);
    git(&directory, &["add", "-A"]);
    write(&directory, "bad_in_stage.rs", GOOD);
    write(&directory, "good_in_stage.rs", PROBLEM);
    std::fs::remove_file(directory.join("gone_from_disk.rs")).unwrap();

    let output = run(&directory, &["--changed"]);

    assert_eq!(reported_files(&output), ["bad_in_stage.rs", "gone_from_disk.rs"]);
    assert_eq!(output.status.code(), Some(FINDINGS));
}

#[test]
fn settings_and_test_modules_apply_to_staged_files() {
    let directory = repository("staged_settings");
    write(&directory, "limpid-lint.toml", "exclude = [\"generated.rs\"]\n");
    write(&directory, "src/lib.rs", "#[cfg(test)]\nmod checks;\n");
    write(&directory, "src/checks.rs", PROBLEM);
    write(&directory, "src/generated.rs", PROBLEM);
    write(&directory, "src/huge.rs", " ".repeat(1024 * 1024 + 1));
    git(&directory, &["add", "-A"]);

    let output = run(&directory, &["--changed"]);

    assert_eq!(stdout(&output), "");
    assert!(stderr(&output).contains(&shown("src/huge.rs: larger than")), "{}", stderr(&output));
    assert_eq!(output.status.code(), Some(FAILED));
}

#[test]
fn nothing_staged_is_clean() {
    let directory = repository("nothing_staged");
    write(&directory, "a.rs", PROBLEM);
    assert_eq!(run(&directory, &["--changed"]).status.code(), Some(CLEAN));
}

#[cfg(unix)]
#[test]
fn staged_links_are_not_source_files() {
    let directory = repository("staged_link");
    std::os::unix::fs::symlink("elsewhere.rs", directory.join("link.rs")).unwrap();
    git(&directory, &["add", "-A"]);
    assert_eq!(run(&directory, &["--changed"]).status.code(), Some(CLEAN));
}

#[test]
fn outside_a_repository_is_an_error() {
    let directory = workspace("not_a_repository");
    // Stops git from finding the repository of this project further up.
    let output = Command::new(PROGRAM)
        .arg("--changed")
        .current_dir(&directory)
        .env("GIT_CEILING_DIRECTORIES", env!("CARGO_TARGET_TMPDIR"))
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(FAILED));
    assert!(stderr(&output).contains("git"), "{}", stderr(&output));
}

#[test]
fn a_real_pre_commit_hook_blocks_the_commit() {
    let directory = repository("hook");
    write(&directory, ".git/hooks/pre-commit", format!("#!/bin/sh\nexec '{PROGRAM}' --changed\n"));
    #[cfg(unix)]
    make_executable(&directory.join(".git/hooks/pre-commit"));
    write(&directory, "a.rs", PROBLEM);
    write(&directory, "b.rs", GOOD);
    git(&directory, &["add", "b.rs"]);

    // `commit FILE` hands the hook a temporary index through GIT_INDEX_FILE.
    git(&directory, &["commit", "-q", "-m", "good"]);
    git(&directory, &["add", "a.rs"]);
    let refused = Command::new("git")
        .args([
            "-c",
            "user.name=test",
            "-c",
            "user.email=test@example.com",
            "commit",
            "-q",
            "-m",
            "bad",
            "a.rs",
        ])
        .current_dir(&directory)
        .output()
        .unwrap();
    assert!(!refused.status.success());
    assert!(stderr(&refused).contains("1 files checked, 1 findings"), "{}", stderr(&refused));
}

#[cfg(unix)]
fn make_executable(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// Git compares names exactly, so a name that opens the directory could still select nothing.
#[test]
fn a_path_in_other_letter_case_selects_the_same_files() {
    let directory = repository("changed_letter_case");
    write(&directory, "src/a.rs", PROBLEM);
    git(&directory, &["add", "-A"]);
    let disk_ignores_case = directory.join("SRC").exists();

    let files = reported_files(&run(&directory, &["--changed", "SRC"]));

    let expected: &[&str] = if disk_ignores_case { &["src/a.rs"] } else { &[] };
    assert_eq!(files, expected);
}

#[cfg(unix)]
#[test]
fn a_staged_link_that_leaves_the_repository_is_skipped() {
    let directory = repository("changed_link");
    std::os::unix::fs::symlink("/", directory.join("outside.rs")).unwrap();
    git(&directory, &["add", "-A"]);
    assert_eq!(run(&directory, &["--changed", "outside.rs"]).status.code(), Some(CLEAN));
}

/// A misspelled path must not make a check in CI pass.
#[test]
fn a_path_unknown_to_disk_and_git_is_an_error() {
    let directory = repository("changed_missing_path");
    write(&directory, "found.rs", GOOD);
    commit(&directory);
    write(&directory, "found.rs", PROBLEM);
    git(&directory, &["add", "-A"]);

    for selection in [&["--changed"][..], &["--since", "HEAD"]] {
        let output = run(&directory, &[selection, &["found.rs", "missing"]].concat());
        assert_eq!(output.status.code(), Some(FAILED), "{selection:?}");
        assert!(stderr(&output).contains("error: missing: "), "{}", stderr(&output));
        assert_eq!(reported_files(&output), ["found.rs"]);
    }
}

#[test]
fn a_deleted_path_that_git_still_knows_is_clean() {
    let directory = repository("changed_deleted_path");
    for name in ["staged/a.rs", "unstaged/a.rs"] {
        write(&directory, name, PROBLEM);
    }
    commit(&directory);
    git(&directory, &["rm", "-rq", "staged"]);
    std::fs::remove_dir_all(directory.join("unstaged")).unwrap();

    for selection in [&["--changed"][..], &["--since", "HEAD"]] {
        for path in ["staged", "staged/a.rs", "unstaged", "unstaged/a.rs"] {
            let output = run(&directory, &[selection, &[path]].concat());
            assert_eq!(output.status.code(), Some(CLEAN), "{selection:?} {path}: {}", stderr(&output));
        }
    }
}
