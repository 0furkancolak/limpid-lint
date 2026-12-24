//! `exclude` and `.gitignore`.

use crate::workspace::{CLEAN, FAILED, git, reported_files, run, stderr, workspace, write};

const PROBLEM: &str = "fn a() { b.2; }\n";

#[test]
fn excluded_paths_are_not_checked() {
    let directory = workspace("exclude");
    write(&directory, "limpid-lint.toml", "exclude = [\"generated/\", \"/src/bindings_*.rs\"]\n");
    write(&directory, "src/kept.rs", PROBLEM);
    write(&directory, "src/bindings_c.rs", PROBLEM);
    write(&directory, "src/deep/generated/a.rs", PROBLEM);

    assert_eq!(reported_files(&run(&directory, &[])), ["src/kept.rs"]);
    // Tools such as pre-commit pass file names, so naming a file does not override `exclude`.
    assert_eq!(run(&directory, &["src/bindings_c.rs"]).status.code(), Some(CLEAN));
    assert_eq!(run(&directory, &["src/deep/generated"]).status.code(), Some(CLEAN));
}

#[test]
fn excluded_paths_are_relative_to_the_settings_file() {
    let directory = workspace("exclude_relative");
    write(&directory, "project/limpid-lint.toml", "exclude = [\"/src/old.rs\"]\n");
    write(&directory, "project/src/old.rs", PROBLEM);
    write(&directory, "here/src/old.rs", PROBLEM);
    let here = directory.join("here");

    assert_eq!(run(&here, &["../project"]).status.code(), Some(CLEAN));

    // Shared settings named with --config count from the current directory.
    assert_eq!(run(&here, &["--config", "../project/limpid-lint.toml"]).status.code(), Some(CLEAN));
}

#[test]
fn a_broken_exclude_pattern_is_an_error() {
    let directory = workspace("exclude_broken");
    write(&directory, "limpid-lint.toml", "exclude = [\"a{b\"]\n");
    let output = run(&directory, &[]);
    assert_eq!(output.status.code(), Some(FAILED));
    assert!(stderr(&output).contains("a{b"), "{}", stderr(&output));
}

#[test]
fn files_ignored_by_git_are_skipped_unless_switched_off() {
    let directory = workspace("gitignore");
    git(&directory, &["init", "-q"]);
    write(&directory, ".gitignore", "/build/\n*.gen.rs\n!keep.gen.rs\n");
    for name in ["src/a.rs", "src/b.gen.rs", "src/keep.gen.rs", "build/c.rs"] {
        write(&directory, name, PROBLEM);
    }

    assert_eq!(reported_files(&run(&directory, &[])), ["src/a.rs", "src/keep.gen.rs"]);
    assert_eq!(reported_files(&run(&directory, &["src"])), ["src/a.rs", "src/keep.gen.rs"]);
    assert_eq!(reported_files(&run(&directory, &["src/b.gen.rs"])), ["src/b.gen.rs"]);

    write(&directory, "limpid-lint.toml", "respect-gitignore = false\n");
    assert_eq!(run_count(&directory), 4);
}

fn run_count(directory: &std::path::Path) -> usize {
    reported_files(&run(directory, &[])).len()
}
