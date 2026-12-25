use super::*;
use crate::source;

const NORMAL_FILE: &str = "src/lib.rs";

/// Lines of `text` that belong to tests, judged by the first column that is not a space.
fn test_lines(text: &str) -> Vec<usize> {
    let parsed = source::parse(text).unwrap();
    let test_code = TestCode::find(Path::new(NORMAL_FILE), &parsed.ast);
    let lines = text.lines().zip(1..).filter(|(line, _)| !line.is_empty());
    lines
        .map(|(line, number)| LineColumn { line: number, column: line.len() - line.trim_start().len() })
        .filter(|position| test_code.contains(*position))
        .map(|position| position.line)
        .collect()
}

#[test]
fn finds_test_modules_and_functions() {
    let text = "fn a() {}
#[cfg(test)]
mod checks {
    fn helper() {}
}
#[test]
fn b() {}
#[tokio::test]
async fn c() {}
#[cfg(all(test, unix))]
fn d() {}
fn e() {}";
    assert_eq!(test_lines(text), [2, 3, 4, 5, 6, 7, 8, 9, 10, 11]);
}

#[test]
fn leaves_other_code_alone() {
    let text = "#[cfg(not(test))]
fn a() {}
#[cfg(any(test, unix))]
mod tests {}
#[inline]
fn test() {}";
    assert!(test_lines(text).is_empty());
}

#[test]
fn an_inner_attribute_marks_the_whole_file() {
    assert_eq!(test_lines("#![cfg(test)]\nfn a() {}"), [1, 2]);
}

#[test]
fn recognises_test_files_by_their_path() {
    for path in ["tests/cli.rs", "tests/common/mod.rs", "src/parser/tests.rs", "src/test.rs"] {
        assert!(is_test_file(Path::new(path)), "missed: {path}");
    }
    for path in ["src/lib.rs", "src/test_code.rs", "src/latests.rs"] {
        assert!(!is_test_file(Path::new(path)), "wrongly recognised: {path}");
    }
}

#[test]
fn recognises_other_test_attributes_and_implementations() {
    let test_items = [
        "#[rstest] fn a() {}",
        "#[rstest::rstest] fn a() {}",
        "#[fixture] fn a() {}",
        "#[test_case(1; \"one\")] fn a() {}",
        "#[quickcheck] fn a() {}",
        "#[wasm_bindgen_test] fn a() {}",
        "#[test_log::test] fn a() {}",
        "#[cfg(test)] impl A {}",
    ];
    for text in test_items {
        assert_eq!(test_lines(text), [1], "missed: {text}");
    }
    for text in ["#[tested] fn a() {}", "#[test::other] fn a() {}", "#[cfg(unix)] impl A {}"] {
        assert!(test_lines(text).is_empty(), "wrongly recognised: {text}");
    }
}
