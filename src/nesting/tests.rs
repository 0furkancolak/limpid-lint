use super::*;

const DEEP: usize = 20_000;

fn is_too_deep(text: &str) -> bool {
    find_too_deep(&text.parse().unwrap()).is_some()
}

#[test]
fn deep_code_is_refused() {
    let brackets = format!("{}{}", "(".repeat(DEEP), ")".repeat(DEEP));
    let operators_in_brackets =
        format!("{}x{}", format!("{}(", "!".repeat(1_000)).repeat(100), ")".repeat(100));
    let repeated = [
        "!",
        "x = ",
        "S {} = ",
        "x = #[a] ",
        "return ",
        "break 'a ",
        "|| ",
        "|a, b| ",
        "|a, b| |c, d| ",
        "x || ",
        "if x {} else ",
        "&'a T<",
        "T<'a, ",
        "T<{ 1 }, ",
        "&raw const ",
    ];
    for part in repeated {
        assert!(is_too_deep(&part.repeat(DEEP)), "accepted: {part}");
    }
    assert!(is_too_deep(&brackets));
    assert!(is_too_deep(&operators_in_brackets));
}

#[test]
fn long_flat_code_is_accepted() {
    let repeated = [
        "let x = f(1, 2);",
        "#[test] fn a() {}",
        "pub fn a() -> Vec<u8> {}",
        "if a < b { c(); }",
        "\"k\" => { f(); }",
        "Some(1) | None => {}",
        "(a, b) => {}",
        "-1 => {}",
        "&A => {}",
        "_ => {}",
        "a || b,",
        "A | B,",
        "|a, b| a + b,",
        "Vec<u8>, Map<K, V>,",
        "row 1 \"text\" name",
        "name = 1",
        "key: value",
    ];
    for part in repeated {
        assert!(!is_too_deep(&format!("{part}\n").repeat(DEEP)), "refused: {part}");
    }
}
