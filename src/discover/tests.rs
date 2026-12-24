use super::*;

#[test]
fn only_a_cargo_target_directory_is_skipped() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    assert!(is_skipped_directory(&root.join("target")));
    assert!(!is_skipped_directory(&root.join("src/target")));
}

#[test]
fn hidden_directories_are_skipped() {
    assert!(is_skipped_directory(Path::new("project/.git")));
    assert!(!is_skipped_directory(Path::new("project/src")));
}

#[test]
fn a_missing_path_is_reported() {
    let discovery = rust_files(&[PathBuf::from("no-such-directory")]);
    assert!(discovery.files.is_empty());
    assert!(discovery.errors.concat().contains("no-such-directory"));
}
