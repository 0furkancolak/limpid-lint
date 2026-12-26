use super::*;

#[test]
fn directories_are_separated_by_slashes() {
    assert_eq!(with_slashes(&Path::new("src").join("a.rs")), "src/a.rs");
}

#[cfg(unix)]
#[test]
fn a_backslash_in_a_name_is_kept() {
    assert_eq!(with_slashes(Path::new(r"src/a\b.rs")), r"src/a\b.rs");
}

#[cfg(windows)]
#[test]
fn the_extended_form_is_not_shown() {
    let directory = canonicalize(Path::new(".")).unwrap();
    assert!(directory.is_absolute());
    assert!(!directory.to_str().unwrap().starts_with(r"\\?\"), "{directory:?}");
    assert_eq!(short_form(Path::new(r"\\?\C:\a")), Some(PathBuf::from(r"C:\a")));
    assert_eq!(short_form(Path::new(r"\\?\UNC\server\share\a")), Some(PathBuf::from(r"\\server\share\a")));
}
