//! `--format json` and `--format github`.

use serde_json::{Value, json};

use crate::workspace::{CLEAN, FAILED, FINDINGS, run, stderr, stdout, workspace, write};

#[test]
fn json_lists_findings_and_errors() {
    let directory = workspace("json");
    write(&directory, "a.rs", "fn a() {\n    b.2;\n}\n");
    write(&directory, "broken.rs", "fn a( {\n");

    let output = run(&directory, &["--format", "json"]);

    assert_eq!(output.status.code(), Some(FAILED));
    let report: Value = serde_json::from_str(&stdout(&output)).unwrap();
    let message = "tuple field `.2` has no name; destructure it or use a struct";
    let finding = json!({"file": "a.rs", "line": 2, "column": 7, "rule": "magic-index", "level": "error", "message": message});
    assert_eq!(report["findings"], json!([finding]));
    assert_eq!(report["errors"][0]["file"], "broken.rs");
    assert_eq!(report["files_checked"], 2);
}

#[test]
fn json_without_findings_is_still_a_document() {
    let directory = workspace("json_clean");
    let output = run(&directory, &["--format=json"]);
    assert_eq!(output.status.code(), Some(CLEAN));
    let report: Value = serde_json::from_str(&stdout(&output)).unwrap();
    assert_eq!(report, json!({"files_checked": 0, "findings": [], "errors": []}));
}

#[test]
fn github_annotations_are_escaped() {
    let directory = workspace("github");
    // A colon cannot be part of a file name on Windows.
    let (name, escaped) =
        if cfg!(windows) { ("a,b 100%.rs", "a%2Cb 100%25.rs") } else { ("a,b:100%.rs", "a%2Cb%3A100%25.rs") };
    write(&directory, name, "fn a() { b.2; }\n");
    write(&directory, "broken.rs", "fn a( {\n");

    let output = run(&directory, &["--format", "github"]);

    let report = stdout(&output);
    let expected =
        format!("::warning file={escaped},line=1,col=12,title=limpid-lint magic-index::tuple field `.2`");
    assert!(report.starts_with(&expected), "{report}");
    assert!(report.contains("::error file=broken.rs,title=limpid-lint::line 1: "), "{report}");
    assert_eq!(output.status.code(), Some(FAILED));
}

#[test]
fn text_is_the_default_and_unknown_formats_are_refused() {
    let directory = workspace("format_names");
    write(&directory, "a.rs", "fn a() { b.2; }\n");
    assert_eq!(stdout(&run(&directory, &[])), stdout(&run(&directory, &["--format", "text"])));
    assert_eq!(run(&directory, &["--format", "text"]).status.code(), Some(FINDINGS));

    let refused = run(&directory, &["--format", "xml"]);
    assert_eq!(refused.status.code(), Some(FAILED));
    assert!(stderr(&refused).contains("text, json, github"));
}

#[test]
fn sarif_describes_rules_results_and_failures() {
    let directory = workspace("sarif");
    write(&directory, "limpid-lint.toml", "[rules.positional-bool]\nlevel = \"warn\"\n");
    write(&directory, "src/a b.rs", "fn a() {\n    b.2;\n    draw(1, true);\n}\n");
    write(&directory, "broken.rs", "fn a( {\n");

    let output = run(&directory, &["--format", "sarif"]);

    let report: Value = serde_json::from_str(&stdout(&output)).unwrap();
    assert_eq!(report["version"], "2.1.0");
    let run = &report["runs"][0];
    assert_eq!(run["tool"]["driver"]["rules"].as_array().unwrap().len(), 12);
    let results = run["results"].as_array().unwrap();
    let levels: Vec<_> = results.iter().map(|result| result["level"].as_str().unwrap()).collect();
    assert_eq!(levels, ["error", "warning"]);
    let location = &results[0]["locations"][0]["physicalLocation"];
    assert_eq!(location["artifactLocation"]["uri"], "src/a%20b.rs");
    let region = json!({"startLine": 2, "startColumn": 7, "endLine": 2, "endColumn": 8});
    assert_eq!(location["region"], region);
    assert_eq!(run["invocations"][0]["executionSuccessful"], false);
    assert_eq!(output.status.code(), Some(FAILED));
}

#[test]
fn pretty_shows_the_source_line_without_colors_in_a_pipe() {
    let directory = workspace("pretty");
    write(&directory, "a.rs", "fn a() { b.2; }\n");
    let report = stdout(&run(&directory, &["--format", "pretty"]));
    assert!(report.starts_with("error[magic-index]: tuple field"), "{report}");
    assert!(report.contains(" --> a.rs:1:12\n  |\n1 | fn a() { b.2; }\n  |            ^\n"), "{report}");
}
