use super::*;
use crate::config::Config;

#[test]
fn the_written_settings_are_valid_and_turn_every_rule_on() {
    let config = Config::parse(&settings()).unwrap();
    for rule in Rule::ALL {
        assert_eq!(config.limit(rule), Some(rule.default_max()), "{rule}");
        assert_eq!(config.includes_tests(rule), rule.includes_tests_by_default(), "{rule}");
    }
}

#[test]
fn the_commented_example_is_valid_too() {
    let text = settings();
    let (_, example) = text.split_once("some of the files:\n").unwrap();
    let example: Vec<&str> = example.lines().map(|line| line.trim_start_matches("# ")).collect();
    assert_eq!(Config::parse(&example.join("\n")).unwrap().overrides.len(), 1);
}
