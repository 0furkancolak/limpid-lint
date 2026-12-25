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
    let nothing_excluded = PathPatterns::new(Path::new("/"), &[]).unwrap();
    let discovery = rust_files(Path::new("no-such-directory"), &nothing_excluded, GitIgnored::Skip);
    assert!(discovery.files.is_empty());
    let paths: Vec<&Path> = discovery.errors.iter().map(|error| error.path.as_path()).collect();
    assert_eq!(paths, [Path::new("no-such-directory")]);
}
