//! Runs the rules on one file.

use std::path::Path;

use crate::config::Config;
use crate::finding::Finding;
use crate::reader::Reader;
use crate::report::ReportedFinding;
use crate::rules::Rule;
use crate::silence::Silences;
use crate::source::{self, ParsedSource};
use crate::test_code::TestCode;
use crate::test_files::TestFiles;

pub struct Checker<'reader> {
    reader: &'reader Reader,
    test_files: TestFiles<'reader>,
}

impl<'reader> Checker<'reader> {
    pub fn new(reader: &'reader Reader) -> Self {
        Self { reader, test_files: TestFiles::new(reader) }
    }

    /// `display` is the name of the file in the report.
    pub fn check(
        &mut self,
        file: &Path,
        display: &Path,
        config: &Config,
    ) -> Result<Vec<ReportedFinding>, String> {
        let text = self.reader.read(file)?;
        let parsed = source::parse(&text)?;
        let silences = Silences::collect(&parsed)?;
        let test_code = self.test_code(file, &parsed);

        let mut findings = run_rules(&parsed, &silences, &test_code, config);
        findings.retain(|finding| !silences.covers(finding));
        findings.sort_by_key(|finding| (finding.start, finding.rule));

        let lines: Vec<&str> = text.lines().collect();
        let reported = findings.into_iter().map(|finding| {
            let line = lines.get(finding.start.line.saturating_sub(1)).copied().unwrap_or_default();
            let level = config.level(finding.rule);
            ReportedFinding::new(display.to_owned(), finding, level, line)
        });
        Ok(reported.collect())
    }

    fn test_code(&mut self, file: &Path, parsed: &ParsedSource<'_>) -> TestCode {
        if self.test_files.contain(file) { TestCode::WholeFile } else { TestCode::find(file, &parsed.ast) }
    }
}

/// All findings outside of excluded test code, including those that a comment silences.
fn run_rules(
    parsed: &ParsedSource<'_>,
    silences: &Silences,
    test_code: &TestCode,
    config: &Config,
) -> Vec<Finding> {
    let is_checked =
        |finding: &Finding| config.includes_tests(finding.rule) || !test_code.contains(finding.start);

    let mut findings = Vec::new();
    for rule in Rule::ALL {
        if let Some(options) = config.options(rule) {
            findings.extend(rule.check(parsed, &options));
        }
    }
    findings.retain(is_checked);

    if let Some(max) = config.limit(Rule::UnusedAllow) {
        let mut useless = silences.without_effect(&findings, |rule| config.limit(rule).is_some(), max);
        useless.retain(is_checked);
        findings.extend(useless);
    }
    findings
}
