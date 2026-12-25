use super::*;

fn error_of(text: &str) -> String {
    match parse(text) {
        Ok(_) => panic!("parsed without an error"),
        Err(error) => error,
    }
}

#[test]
fn syntax_errors_name_the_line() {
    assert!(error_of("fn a() {}\nfn b( {}\n").starts_with("line 2:"));
    assert!(error_of("fn a() {}\nstruct 5;\n").starts_with("line 2:"));
}

#[test]
fn a_shebang_and_a_byte_order_mark_are_ignored() {
    let parsed = parse("\u{feff}#!/usr/bin/env run\nfn a() {}\n").unwrap();
    assert_eq!(parsed.text, "\nfn a() {}\n");
    assert_eq!(parsed.ast.items.len(), 1);
}

#[test]
fn an_inner_attribute_is_not_a_shebang() {
    assert_eq!(parse("#![allow(dead_code)]\n").unwrap().ast.attrs.len(), 1);
}

#[test]
fn deep_nesting_is_an_error_instead_of_a_crash() {
    let text = format!("fn a() {{\n{}x }}", "!".repeat(100_000));
    assert_eq!(error_of(&text), "line 2: the code is nested too deeply");
}
