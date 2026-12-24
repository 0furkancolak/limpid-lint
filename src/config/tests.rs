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
fn rejects_unknown_names_and_wrong_types() {
    let invalid = [
        "[rules.magic-indx]\nmax = 1",
        "[rules.magic-index]\nmaximum = 1",
        "[rules.magic-index]\nmax = -1",
        "[rules.magic-index]\nenabled = \"no\"",
        "[rule.magic-index]\nmax = 1",
        "[rules",
    ];
    for text in invalid {
        assert!(Config::parse(text).is_err(), "accepted: {text}");
    }
}

#[test]
fn an_explicit_file_must_exist() {
    let error = Config::load(Some(Path::new("no-such-dir/none.toml"))).unwrap_err();
    assert!(error.contains("no-such-dir/none.toml"), "{error}");
}
