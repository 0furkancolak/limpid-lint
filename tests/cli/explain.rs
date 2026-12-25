//! `--explain RULE` and the list of allowed chain starts.

use crate::workspace::{CLEAN, FAILED, FINDINGS, run, stderr, stdout, workspace, write};

const RULES: [&str; 12] = [
    "positional-bool",
    "magic-index",
    "large-test-module",
    "long-method-chain",
    "long-closure-chain",
    "unused-allow",
    "long-match-arm",
    "long-condition",
    "negated-name",
    "short-name",
    "large-tuple-return",
    "commented-out-code",
];

#[test]
fn every_rule_is_explained() {
    let directory = workspace("explain");
    for rule in RULES {
        let output = run(&directory, &["--explain", rule]);
        assert_eq!(output.status.code(), Some(CLEAN), "{rule}");
        let text = stdout(&output);
        assert!(text.starts_with(rule) && text.contains(&format!("[rules.{rule}]")), "{text}");
    }
}

#[test]
fn an_unknown_rule_lists_the_known_ones() {
    let output = run(&workspace("explain_unknown"), &["--explain", "nonsense"]);
    assert_eq!(output.status.code(), Some(FAILED));
    for rule in RULES {
        assert!(stderr(&output).contains(rule), "{}", stderr(&output));
    }
}

#[test]
fn chains_from_configured_starts_are_allowed() {
    let directory = workspace("allowed_starts");
    let chain = ".a(1).b(2).c(3).d(4).e(5).f(6).g(7)";
    write(&directory, "command.rs", format!("fn a() {{ std::process::Command::new(x){chain}; }}\n"));
    write(&directory, "builder.rs", format!("fn a() {{ Server::builder(){chain}; }}\n"));
    write(&directory, "query.rs", format!("fn a() {{ Query::select(x){chain}; }}\n"));

    let report = stdout(&run(&directory, &[]));
    assert!(report.starts_with("query.rs:1:") && report.lines().count() == 1, "{report}");

    let settings = "[rules.long-method-chain]\nallowed-starts = [\"Query::select\"]\n";
    write(&directory, "limpid-lint.toml", settings);
    assert_eq!(stdout(&run(&directory, &[])).lines().count(), 2);

    write(&directory, "limpid-lint.toml", "[rules.magic-index]\nallowed-starts = [\"a\"]\n");
    let refused = run(&directory, &[]);
    assert_eq!(refused.status.code(), Some(FAILED));
    assert!(stderr(&refused).contains("allowed-starts"));
    assert_ne!(refused.status.code(), Some(FINDINGS));
}
