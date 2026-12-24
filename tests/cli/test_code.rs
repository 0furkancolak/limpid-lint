//! Which files count as tests.

use crate::workspace::{reported_files, run, workspace, write};

const PROBLEM: &str = "fn a() { b.2; }\n";

#[test]
fn files_of_test_modules_are_found_through_their_parents() {
    let directory = workspace("linked_tests");
    write(&directory, "Cargo.toml", "");
    write(&directory, "src/lib.rs", "#[cfg(test)]\nmod checks;\nmod parser;\n");
    write(&directory, "src/checks.rs", format!("mod helpers;\n{PROBLEM}"));
    write(&directory, "src/checks/helpers.rs", PROBLEM);
    write(&directory, "src/parser/mod.rs", format!("#[cfg(test)]\nmod samples;\nmod token;\n{PROBLEM}"));
    write(&directory, "src/parser/samples/mod.rs", PROBLEM);
    write(&directory, "src/parser/token.rs", PROBLEM);

    let expected = ["src/parser/mod.rs", "src/parser/token.rs"];
    assert_eq!(reported_files(&run(&directory, &[])), expected);
    // The parent is looked up even when only the file itself is checked.
    assert!(reported_files(&run(&directory, &["src/checks/helpers.rs"])).is_empty());
}

#[test]
fn a_module_without_a_parent_or_with_a_broken_one_is_normal_code() {
    let directory = workspace("unlinked");
    write(&directory, "src/lib.rs", "fn a( {\n");
    write(&directory, "src/alone.rs", PROBLEM);
    assert_eq!(reported_files(&run(&directory, &["src/alone.rs"])), ["src/alone.rs"]);
}
