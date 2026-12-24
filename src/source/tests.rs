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
    let depth = 100_000;
    let brackets = format!("{}{}", "(".repeat(depth), ")".repeat(depth));
    let operators = format!("{}x", "!".repeat(depth));
    let mixed = format!("{}x{}", format!("{}(", "!".repeat(1_000)).repeat(100), ")".repeat(100));
    let blocks = format!("{}x", "S {} = ".repeat(depth));
    for expression in [brackets, operators, mixed, blocks] {
        assert!(error_of(&format!("fn a() {{ {expression} }}")).contains("nested too deeply"));
    }
}

#[test]
fn long_flat_code_is_not_deep() {
    let statements = "let x = f(1, 2);\n".repeat(10_000);
    let functions = "#[test]\nfn a() {}\nfn b() {}\n".repeat(5_000);
    assert!(parse(&format!("{functions} fn b() {{ {statements} }}")).is_ok());
}
