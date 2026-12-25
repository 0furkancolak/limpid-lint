use super::*;

#[test]
fn an_empty_file_keeps_every_default() {
    let config = Config::parse("").unwrap();
    for rule in Rule::ALL {
        let expected = (rule.activation() == Activation::Default).then_some(rule.default_max());
        assert_eq!(config.limit(rule), expected);
        assert_eq!(config.level(rule), Level::Error);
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

#[test]
fn later_rules_run_only_when_the_file_names_them() {
    let original = ["positional-bool", "magic-index", "large-test-module", "long-method-chain"];
    let original = [&original[..], &["long-closure-chain", "unused-allow"]].concat();
    let active = Rule::ALL.into_iter().filter(|rule| Config::default().limit(*rule).is_some());
    assert_eq!(active.map(Rule::name).collect::<Vec<_>>(), original);

    let config = Config::parse("[rules.short-name]\n[rules.long-condition]\nenabled = false\n").unwrap();
    assert_eq!(config.limit(Rule::ShortName), Some(Rule::ShortName.default_max()));
    assert_eq!(config.limit(Rule::LongCondition), None);
}

#[test]
fn a_rule_can_be_a_warning() {
    let config = Config::parse("[rules.magic-index]\nlevel = \"warn\"\n").unwrap();
    assert_eq!(config.level(Rule::MagicIndex), Level::Warn);
    assert_eq!(config.limit(Rule::MagicIndex), Some(Rule::MagicIndex.default_max()));
    assert!(Config::parse("[rules.magic-index]\nlevel = \"loud\"\n").is_err());
}

#[test]
fn an_override_replaces_only_what_it_mentions() {
    let mut config = Config::parse(
        "[rules.magic-index]\nmax = 3\nlevel = \"warn\"
[[overrides]]\npaths = [\"benches/\"]\nrules.magic-index.max = 9\nrules.short-name = {}",
    )
    .unwrap();
    let rules = config.overrides.remove(0).rules;
    config.apply(&rules);

    assert_eq!(config.limit(Rule::MagicIndex), Some(9));
    assert_eq!(config.level(Rule::MagicIndex), Level::Warn);
    assert!(config.limit(Rule::ShortName).is_some());
}

#[test]
fn mistakes_in_overrides_are_errors() {
    let invalid = [
        "[[overrides]]\npaths = [\"a\"]",
        "[[overrides]]\nrules.magic-index.max = 1",
        "[[overrides]]\npaths = [\"a\"]\nrules.magic-indx.max = 1",
        "[[overrides]]\npaths = [\"a\"]\nrules.magic-index.allowed-starts = [\"a\"]",
    ];
    for text in invalid {
        assert!(Config::parse(text).is_err(), "accepted: {text}");
    }
}
