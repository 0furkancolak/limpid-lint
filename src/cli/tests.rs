use super::*;

fn parse_all(arguments: &[&str]) -> Result<Command, String> {
    parse(arguments.iter().map(OsString::from))
}

fn check(config: Option<&str>, paths: &[&str]) -> Command {
    let paths = paths.iter().map(PathBuf::from).collect();
    Command::Check(CheckOptions { config: config.map(PathBuf::from), paths, ..CheckOptions::default() })
}

#[test]
fn checks_the_current_directory_by_default() {
    assert_eq!(parse_all(&[]), Ok(check(None, &["."])));
}

#[test]
fn reads_config_and_paths() {
    assert_eq!(
        parse_all(&["src", "--config", "a.toml", "tests"]),
        Ok(check(Some("a.toml"), &["src", "tests"]))
    );
}

#[test]
fn reads_config_written_with_an_equals_sign() {
    assert_eq!(parse_all(&["--config=a.toml", "src"]), Ok(check(Some("a.toml"), &["src"])));
    assert_eq!(parse_all(&["--config=a=b.toml"]), Ok(check(Some("a=b.toml"), &["."])));
}

#[test]
fn rejects_an_empty_config_path_and_similar_options() {
    assert!(parse_all(&["--config="]).unwrap_err().contains("--config needs"));
    assert!(parse_all(&["--config", ""]).unwrap_err().contains("--config needs"));
    assert!(parse_all(&["--configs=a.toml"]).unwrap_err().contains("unknown option"));
}

#[test]
fn treats_everything_after_a_double_dash_as_a_path() {
    assert_eq!(parse_all(&["--", "--help"]), Ok(check(None, &["--help"])));
}

#[test]
fn recognises_help() {
    assert_eq!(parse_all(&["src", "--help"]), Ok(Command::Help));
}

#[test]
fn recognises_version() {
    assert_eq!(parse_all(&["--version"]), Ok(Command::Version));
    assert_eq!(parse_all(&["-V"]), Ok(Command::Version));
}

#[test]
fn rejects_unknown_options_and_a_missing_config_path() {
    assert!(parse_all(&["--fast"]).unwrap_err().contains("--fast"));
    assert!(parse_all(&["--config"]).unwrap_err().contains("--config"));
}

#[test]
fn reads_format_and_selection() {
    let expected = CheckOptions {
        format: Format::Json,
        selection: Selection::Changed,
        paths: vec![PathBuf::from("src")],
        ..CheckOptions::default()
    };
    assert_eq!(parse_all(&["--changed", "--format=json", "src"]), Ok(Command::Check(expected)));
    assert!(parse_all(&["--changed=yes"]).unwrap_err().contains("unknown option"));
}

#[test]
fn explains_known_rules_only() {
    assert_eq!(parse_all(&["--explain", "magic-index"]), Ok(Command::Explain(Rule::MagicIndex)));
    assert!(parse_all(&["--explain=magic"]).unwrap_err().contains("magic-index"));
    assert!(parse_all(&["--explain"]).unwrap_err().contains("--explain needs"));
}

#[test]
fn every_described_option_is_understood() {
    for option in &options::ALL {
        for name in option.short.into_iter().chain([option.long]) {
            let error = parse_all(&[name, "value"]).err().unwrap_or_default();
            assert!(!error.contains("unknown option"), "{name}: {error}");
        }
    }
}

#[test]
fn init_is_a_command_only_in_the_first_place() {
    assert_eq!(parse_all(&["init"]), Ok(Command::Init));
    assert!(parse_all(&["init", "src"]).is_err());
    assert_eq!(parse_all(&["./init"]), Ok(check(None, &["./init"])));
    assert_eq!(parse_all(&["src", "init"]), Ok(check(None, &["src", "init"])));
}

#[test]
fn combinations_without_a_meaning_are_refused() {
    let refused: [&[&str]; 12] = [
        &["--changed", "--since", "main"],
        &["--since", "main", "--since", "other"],
        &["--stats", "--fix"],
        &["--diff", "--fix"],
        &["--fix", "--changed"],
        &["--diff", "--changed"],
        &["--watch", "--since", "main"],
        &["--watch", "--format", "json"],
        &["--write-baseline", "b", "--changed"],
        &["--write-baseline", "b", "--baseline", "b"],
        &["--diff", "--baseline", "b"],
        &["--stats", "--format", "json"],
    ];
    for arguments in refused {
        assert!(parse_all(arguments).is_err(), "accepted: {arguments:?}");
    }
    let accepted: [&[&str]; 5] = [
        &["--since", "main", "--baseline", "b", "--format", "sarif"],
        &["--fix", "--since=main"],
        &["--fix", "--format", "json"],
        &["--stats", "--changed", "--baseline", "b"],
        &["--watch", "--baseline", "b", "--format", "pretty"],
    ];
    for arguments in accepted {
        assert!(parse_all(arguments).is_ok(), "refused: {arguments:?}");
    }
}
