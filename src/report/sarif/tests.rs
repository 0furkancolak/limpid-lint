use super::*;

#[test]
fn paths_become_uris() {
    assert_eq!(uri(Path::new("src/a b:ş.rs")), "src/a%20b%3A%C5%9F.rs");
    assert_eq!(uri(Path::new("../x.rs")), "../x.rs");
    assert_eq!(uri(Path::new("/tmp/x.rs")), "file:///tmp/x.rs");
}
