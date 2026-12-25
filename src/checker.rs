//! Runs the rules on one file.

use std::path::Path;

use crate::config::Config;
use crate::finding::Finding;
use crate::fix::{self, Line};
use crate::reader::Reader;
use crate::report::ReportedFinding;
use crate::rules::Rule;
use crate::silence::{Silences, UselessAllow};
use crate::source::{self, ParsedSource};
use crate::test_code::TestCode;
use crate::test_files::TestFiles;

pub struct Checker<'reader> {
    reader: &'reader Reader,
    test_files: TestFiles<'reader>,
}

struct Inspection<'text> {
    findings: Vec<Finding>,
    useless_allows: Vec<UselessAllow<'text>>,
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
        let Inspection { mut findings, useless_allows } = self.inspect(file, &parsed, config)?;
        findings.extend(useless_allows.into_iter().map(|allow| allow.finding));
        findings.sort_by_key(|finding| (finding.start, finding.rule));

        let lines: Vec<&str> = text.lines().collect();
        let reported = findings.into_iter().map(|finding| {
            let line = lines.get(finding.start.line.saturating_sub(1)).copied().unwrap_or_default();
            let level = config.level(finding.rule);
            ReportedFinding::new(display.to_owned(), finding, level, line)
        });
        Ok(reported.collect())
    }

    /// The lines of `text` with everything that can be fixed safely, or `None` if that is nothing.
    pub fn fix<'text>(
        &mut self,
        file: &Path,
        text: &'text str,
        config: &Config,
    ) -> Result<Option<Vec<Line<'text>>>, String> {
        let parsed = source::parse(text)?;
        let inspection = self.inspect(file, &parsed, config)?;
        fix::fix(text, &parsed, &inspection.useless_allows)
    }

    /// Everything to report, without what a comment silences.
    fn inspect<'text>(
        &mut self,
        file: &Path,
        parsed: &ParsedSource<'text>,
        config: &Config,
    ) -> Result<Inspection<'text>, String> {
        let silences = Silences::collect(parsed)?;
        let test_code = self.test_code(file, parsed);
        let is_checked =
            |finding: &Finding| config.includes_tests(finding.rule) || !test_code.contains(finding.start);

        let mut findings = run_rules(parsed, config);
        findings.retain(is_checked);
        let mut useless_allows = match config.limit(Rule::UnusedAllow) {
            Some(max) => silences.without_effect(&findings, |rule| config.limit(rule).is_some(), max),
            None => Vec::new(),
        };
        useless_allows.retain(|allow| is_checked(&allow.finding) && !silences.covers(&allow.finding));
        findings.retain(|finding| !silences.covers(finding));
        Ok(Inspection { findings, useless_allows })
    }

    fn test_code(&mut self, file: &Path, parsed: &ParsedSource<'_>) -> TestCode {
        if self.test_files.contain(file) { TestCode::WholeFile } else { TestCode::find(file, &parsed.ast) }
    }
}

fn run_rules(parsed: &ParsedSource<'_>, config: &Config) -> Vec<Finding> {
    let mut findings = Vec::new();
    for rule in Rule::ALL {
        if let Some(options) = config.options(rule) {
            findings.extend(rule.check(parsed, &options));
        }
    }
    findings
}
