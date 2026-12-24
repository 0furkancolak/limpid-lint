use super::*;

#[test]
fn keeps_regular_files_and_drops_links_and_submodules() {
    let raw = ":000000 100644 0 1 A\0src/a b.rs\0:100644 100755 1 2 M\0run.rs\0\
               :000000 120000 0 3 A\0link.rs\0:000000 160000 0 4 A\0module\0";
    assert_eq!(regular_files(raw), [PathBuf::from("src/a b.rs"), PathBuf::from("run.rs")]);
}

#[test]
fn an_empty_or_cut_off_diff_has_no_files() {
    assert!(regular_files("").is_empty());
    assert!(regular_files(":000000 100644 0 1 A").is_empty());
}
