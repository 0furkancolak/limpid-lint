use crate::rules::Rule;
use crate::rules::test_support::{
    assert_all_reported, assert_none_reported, in_function, reported_lines, reported_lines_with_max,
};

#[test]
fn reports_unlabelled_literals() {
    assert_all_reported(
        Rule::PositionalBool,
        &[
            "render(true);",
            "render(page, false);",
            "page.render(3, true);",
            "Options(true, false);",
            "Window::open(title, true);",
            "(callbacks.open)(true);",
            "println!(\"{}\", render(page, true));",
        ],
    );
}

#[test]
fn leaves_labelled_and_plain_values_alone() {
    assert_none_reported(
        Rule::PositionalBool,
        &[
            "render(page, is_draft);",
            "render(page, Mode::Draft);",
            "options.append(true).create(true);",
            "set_visible(true);",
            "Some(true);",
            "Value::Bool(false);",
            "Cell::new(true);",
            "drop(true);",
            "std::hint::black_box(true);",
            "flag.store(true, Ordering::Relaxed);",
            "seen.insert(key, true);",
            "value.map_or(false, check);",
            "std::mem::replace(&mut done, true);",
            "let options = Options { draft: true };",
            "assert_eq!(done, true);",
            "matches!(event, Event::Resize(3, true));",
            "render(page, \"true\");",
        ],
    );
}

#[test]
fn reports_nested_calls_on_their_own_lines() {
    let text = in_function(&["outer(", "inner(true),", "false);"]);
    let mut lines = reported_lines(Rule::PositionalBool, &text);
    lines.sort_unstable();
    assert_eq!(lines, [2, 3]);
}

#[test]
fn the_threshold_counts_literals_in_one_call() {
    let text = in_function(&["one(a, true);", "two(true, false);"]);
    assert_eq!(reported_lines_with_max(Rule::PositionalBool, &text, 1), [2]);
}
