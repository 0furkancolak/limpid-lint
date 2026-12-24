use crate::rules::Rule;
use crate::rules::test_support::{
    assert_all_reported, assert_none_reported, in_function, reported_lines_with_max,
};

#[test]
fn reports_numbers_without_a_name() {
    assert_all_reported(
        Rule::MagicIndex,
        &[
            "let city = row.2;",
            "let nested = row.0.1;",
            "let city = fields[4];",
            "let city = fields[(4)];",
            "let city = fields[4 as usize];",
            "let hex = fields[0x04];",
            "let header = &bytes[4..8];",
            "let header = &bytes[..=8];",
            "let rest = &bytes[start..12];",
            "println!(\"{}\", row.1);",
        ],
    );
}

#[test]
fn leaves_named_and_first_elements_alone() {
    assert_none_reported(
        Rule::MagicIndex,
        &[
            "let inner = wrapper.0;",
            "let first = fields[0];",
            "let city = row.city;",
            "let city = fields[CITY];",
            "let next = fields[position + 1];",
            "let header = &bytes[HEADER_START..HEADER_END];",
            "let all = &bytes[..];",
            "let price = prices[\"4\"];",
            "let city = fields[CITY as usize];",
            "let buffer = [0; 16];",
        ],
    );
}

#[test]
fn the_threshold_is_the_largest_allowed_index() {
    let text = in_function(&["a.2;", "a.3;", "a[2];", "a[3];"]);
    assert_eq!(reported_lines_with_max(Rule::MagicIndex, &text, 2), [2, 4]);
}
