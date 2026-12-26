//! SARIF 2.1.0, the format that code scanning services read.
//! <https://docs.oasis-open.org/sarif/sarif/v2.1.0/sarif-v2.1.0.html>

use std::fmt::Write as _;
use std::io::{self, Write};
use std::path::{Component, Path};

use serde_json::{Value, json};

use super::{Report, ReportedFinding};
use crate::config::Level;
use crate::explain;
use crate::rules::Rule;

#[cfg(test)]
mod tests;

const SCHEMA: &str = "https://json.schemastore.org/sarif-2.1.0.json";

pub fn write(report: &Report, output: &mut impl Write) -> io::Result<()> {
    let run = json!({
        "tool": { "driver": {
            "name": env!("CARGO_PKG_NAME"),
            "version": env!("CARGO_PKG_VERSION"),
            "rules": Rule::ALL.map(rule_description),
        }},
        "columnKind": "unicodeCodePoints",
        "invocations": [{
            "executionSuccessful": report.errors.is_empty(),
            "toolExecutionNotifications": report.errors.iter().map(|error| json!({
                "level": "error",
                "message": { "text": error.message },
                "locations": [{ "physicalLocation": { "artifactLocation": { "uri": uri(&error.path) } } }],
            })).collect::<Vec<_>>(),
        }],
        "results": report.findings.iter().map(result).collect::<Vec<_>>(),
    });
    let document = json!({ "$schema": SCHEMA, "version": "2.1.0", "runs": [run] });
    serde_json::to_writer_pretty(&mut *output, &document)?;
    writeln!(output)
}

fn rule_description(rule: Rule) -> Value {
    json!({ "id": rule.name(), "shortDescription": { "text": explain::reason(rule) } })
}

fn result(reported: &ReportedFinding) -> Value {
    let finding = &reported.finding;
    let level = match reported.level {
        Level::Error => "error",
        Level::Warn => "warning",
    };
    json!({
        "ruleId": finding.rule.name(),
        "level": level,
        "message": { "text": finding.message },
        "locations": [{ "physicalLocation": {
            "artifactLocation": { "uri": uri(&reported.path) },
            "region": {
                "startLine": finding.start.line,
                "startColumn": finding.start.column + 1,
                "endLine": finding.end.line,
                "endColumn": finding.end.column + 1,
            },
        }}],
    })
}

/// A relative path stays relative, so the service can find the file in its own checkout.
fn uri(path: &Path) -> String {
    let mut uri = String::new();
    if path.is_absolute() {
        uri.push_str("file://");
    }
    for component in path.components() {
        if matches!(component, Component::RootDir) {
            continue;
        }
        if !uri.is_empty() {
            uri.push('/');
        }
        // The colon of a drive such as `C:` stays as it is.
        if let Component::Prefix(drive) = component {
            uri.push_str(&drive.as_os_str().to_string_lossy());
            continue;
        }
        uri.push_str(&percent_encoded(component.as_os_str().as_encoded_bytes()));
    }
    uri
}

fn percent_encoded(name: &[u8]) -> String {
    let mut encoded = String::new();
    for &byte in name {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            // Writing to a `String` cannot fail.
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}
