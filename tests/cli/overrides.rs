//! Different settings for some directories.

use crate::workspace::{FAILED, reported_files, run, stderr, workspace, write};

const PROBLEM: &str = "fn a() { b.2; }\n";

#[test]
fn directories_can_have_their_own_settings() {
    let directory = workspace("overrides");
    let settings = "
[[overrides]]
paths = [\"examples/\", \"benches/\"]
rules.magic-index.enabled = false

[[overrides]]
paths = [\"benches/strict.rs\"]
rules.magic-index = { enabled = true, max = 1 }
";
    write(&directory, "limpid-lint.toml", settings);
    for name in ["src/a.rs", "examples/a.rs", "benches/a.rs", "benches/strict.rs"] {
        write(&directory, name, PROBLEM);
    }
    assert_eq!(reported_files(&run(&directory, &[])), ["benches/strict.rs", "src/a.rs"]);
}

#[test]
fn a_broken_pattern_in_an_override_is_an_error() {
    let directory = workspace("overrides_broken");
    write(&directory, "limpid-lint.toml", "[[overrides]]\npaths = [\"a{b\"]\nrules.magic-index.max = 1\n");
    let output = run(&directory, &[]);
    assert_eq!(output.status.code(), Some(FAILED));
    assert!(stderr(&output).contains("a{b"), "{}", stderr(&output));
}
