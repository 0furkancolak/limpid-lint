use super::*;

#[test]
fn paths_become_uris() {
    assert_eq!(uri(Path::new("src/a b:ş.rs")), "src/a%20b%3A%C5%9F.rs");
    assert_eq!(uri(Path::new("../x.rs")), "../x.rs");
    let absolute = if cfg!(windows) { r"C:\tmp\x.rs" } else { "/tmp/x.rs" };
    let expected = if cfg!(windows) { "file:///C:/tmp/x.rs" } else { "file:///tmp/x.rs" };
    assert_eq!(uri(Path::new(absolute)), expected);
}
