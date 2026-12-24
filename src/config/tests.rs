use super::*;

#[test]
fn an_empty_file_keeps_every_default() {
    let config = Config::parse("").unwrap();
    for rule in Rule::ALL {
        assert_eq!(config.limit(rule), Some(rule.default_max()));
    }
}

#[test]
fn a_rule_can_be_switched_off_or_given_a_threshold() {
    let config = Config::parse(
        "[rules.magic-index]\nenabled = false\nmax = 9\n[rules.large-test-module]\nmax = 200\n",
    )
    .unwrap();

    assert_eq!(config.limit(Rule::MagicIndex), None);
    assert_eq!(config.limit(Rule::LargeTestModule), Some(200));
    assert_eq!(config.limit(Rule::PositionalBool), Some(Rule::PositionalBool.default_max()));
}

#[test]
fn only_magic_index_leaves_tests_alone_by_default() {
    let config = Config::default();
    for rule in Rule::ALL {
        assert_eq!(config.includes_tests(rule), rule != Rule::MagicIndex);
    }

    let config = Config::parse("[rules.magic-index]\ninclude-tests = true\n").unwrap();
    assert!(config.includes_tests(Rule::MagicIndex));
}

#[test]
fn rejects_unknown_names_and_wrong_types() {
    let invalid = [
        "[rules.magic-indx]\nmax = 1",
        "[rules.magic-index]\nmaximum = 1",
        "[rules.magic-index]\nmax = -1",
        "[rules.magic-index]\nenabled = \"no\"",
        "[rules.magic-index]\ninclude-tests = 1",
        "[rule.magic-index]\nmax = 1",
        "[rules",
    ];
    for text in invalid {
        assert!(Config::parse(text).is_err(), "accepted: {text}");
    }
}

#[test]
fn an_explicit_file_must_exist() {
    let error = Config::load(Path::new("no-such-dir/none.toml")).unwrap_err();
    assert!(error.contains("no-such-dir/none.toml"), "{error}");
}

#[test]
fn allowed_starts_must_be_function_names_of_the_right_rule() {
    let config = Config::parse("[rules.long-method-chain]\nallowed-starts = [\"Query::select\"]").unwrap();
    assert_eq!(config.options(Rule::LongMethodChain).unwrap().allowed_starts, ["Query::select"]);

    assert!(Config::parse("[rules.long-method-chain]\nallowed-starts = [\"a b\"]").is_err());
    assert!(Config::parse("[rules.magic-index]\nallowed-starts = [\"a\"]").is_err());
}
