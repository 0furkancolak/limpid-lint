//! `--since REF`: what a branch changed.

use crate::workspace::{FAILED, git, reported_files, run, stderr, workspace, write};

const PROBLEM: &str = "fn a() { b.2; }\n";

#[test]
fn only_files_changed_on_the_branch_are_checked() {
    let directory = workspace("since");
    git(&directory, &["init", "-q", "-b", "main"]);
    for name in ["old.rs", "edited.rs", "deleted.rs", "changed_on_main.rs"] {
        write(&directory, name, "fn a() {}\n");
    }
    write(&directory, "old.rs", PROBLEM);
    git(&directory, &["add", "-A"]);
    git(&directory, &["commit", "-q", "-m", "start"]);
    git(&directory, &["switch", "-q", "-c", "work"]);
    write(&directory, "src/added.rs", PROBLEM);
    std::fs::remove_file(directory.join("deleted.rs")).unwrap();
    git(&directory, &["add", "-A"]);
    git(&directory, &["commit", "-q", "-m", "work"]);
    git(&directory, &["switch", "-q", "main"]);
    write(&directory, "changed_on_main.rs", PROBLEM);
    git(&directory, &["commit", "-q", "-a", "-m", "later"]);
    git(&directory, &["switch", "-q", "work"]);
    // Not committed yet, but part of the work on this branch.
    write(&directory, "edited.rs", PROBLEM);

    assert_eq!(reported_files(&run(&directory, &["--since", "main"])), ["edited.rs", "src/added.rs"]);
    assert_eq!(reported_files(&run(&directory, &["--since=main", "src"])), ["src/added.rs"]);
}

#[test]
fn references_that_cannot_be_compared_are_errors() {
    let directory = workspace("since_errors");
    git(&directory, &["init", "-q", "-b", "main"]);
    write(&directory, "a.rs", PROBLEM);
    git(&directory, &["add", "-A"]);
    git(&directory, &["commit", "-q", "-m", "one"]);
    git(&directory, &["switch", "-q", "--orphan", "unrelated"]);
    git(&directory, &["commit", "-q", "--allow-empty", "-m", "two"]);

    for (reference, message) in
        [("nonsense", "does not know"), ("--output=x", "does not know"), ("main", "no common commit")]
    {
        let output = run(&directory, &["--since", reference]);
        assert_eq!(output.status.code(), Some(FAILED), "{reference}");
        assert!(stderr(&output).contains(message), "{}", stderr(&output));
    }
}
