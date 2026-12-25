//! Prints the result for people, for programs and for GitHub Actions.

use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::config::Level;
use crate::finding::Finding;

#[cfg(test)]
mod tests;

/// Generated files can have very long lines, and one line can have many findings.
const MAX_CODE_LENGTH: usize = 400;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Format {
    #[default]
    Text,
    Json,
    Github,
}

impl Format {
    const ALL: [Self; 3] = [Self::Text, Self::Json, Self::Github];

    fn name(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Json => "json",
            Self::Github => "github",
        }
    }

    pub fn from_name(name: &str) -> Result<Self, String> {
        let known = || Self::ALL.map(Self::name).join(", ");
        let format = Self::ALL.into_iter().find(|format| format.name() == name);
        format.ok_or_else(|| format!("unknown format `{name}`, expected one of: {}", known()))
    }
}

#[derive(Debug, Default)]
pub struct Report {
    pub findings: Vec<ReportedFinding>,
    pub errors: Vec<FileError>,
    pub files_checked: usize,
}

/// A finding together with everything that is needed to show it.
#[derive(Debug)]
pub struct ReportedFinding {
    pub path: PathBuf,
    pub finding: Finding,
    pub level: Level,
    /// The line of source code where the finding starts.
    pub code: String,
}

impl ReportedFinding {
    pub fn new(path: PathBuf, finding: Finding, level: Level, line: &str) -> Self {
        Self { path, finding, level, code: line.chars().take(MAX_CODE_LENGTH).collect() }
    }
}

/// A file or directory that could not be checked.
#[derive(Debug)]
pub struct FileError {
    pub path: PathBuf,
    pub message: String,
}

impl Report {
    pub fn write(&self, output: &mut impl Write, format: Format) -> io::Result<()> {
        match format {
            Format::Text => self.write_text(output),
            Format::Json => self.write_json(output),
            Format::Github => self.write_github(output),
        }
    }

    fn write_text(&self, output: &mut impl Write) -> io::Result<()> {
        for ReportedFinding { path, finding, level, .. } in &self.findings {
            let line = finding.start.line;
            let column = finding.display_column();
            let level = if *level == Level::Warn { "warning: " } else { "" };
            let rule = finding.rule;
            writeln!(output, "{}:{line}:{column}: {level}{rule}: {}", path.display(), finding.message)?;
        }
        Ok(())
    }

    fn write_json(&self, output: &mut impl Write) -> io::Result<()> {
        let report = JsonReport {
            files_checked: self.files_checked,
            findings: self.findings.iter().map(JsonFinding::new).collect(),
            errors: self.errors.iter().map(JsonError::new).collect(),
        };
        serde_json::to_writer_pretty(&mut *output, &report)?;
        writeln!(output)
    }

    /// <https://docs.github.com/actions/reference/workflow-commands-for-github-actions>
    fn write_github(&self, output: &mut impl Write) -> io::Result<()> {
        for ReportedFinding { path, finding, level, .. } in &self.findings {
            // `error` is reserved for files that could not be checked.
            let command = if *level == Level::Warn { "notice" } else { "warning" };
            let file = escape_property(path);
            let line = finding.start.line;
            let column = finding.display_column();
            let message = escape_message(&finding.message);
            let title = format!("limpid-lint {}", finding.rule);
            writeln!(output, "::{command} file={file},line={line},col={column},title={title}::{message}")?;
        }
        for error in &self.errors {
            let file = escape_property(&error.path);
            writeln!(output, "::error file={file},title=limpid-lint::{}", escape_message(&error.message))?;
        }
        Ok(())
    }
}

/// Without this, a line break in a file name could start a workflow command of its own.
fn escape_message(text: &str) -> String {
    text.replace('%', "%25").replace('\r', "%0D").replace('\n', "%0A")
}

fn escape_property(path: &Path) -> String {
    escape_message(&path.to_string_lossy()).replace(':', "%3A").replace(',', "%2C")
}

#[derive(Serialize)]
struct JsonReport<'report> {
    files_checked: usize,
    findings: Vec<JsonFinding<'report>>,
    errors: Vec<JsonError<'report>>,
}

#[derive(Serialize)]
struct JsonFinding<'report> {
    file: String,
    line: usize,
    column: usize,
    rule: &'static str,
    level: Level,
    message: &'report str,
}

impl<'report> JsonFinding<'report> {
    fn new(reported: &'report ReportedFinding) -> Self {
        let ReportedFinding { path, finding, level, .. } = reported;
        Self {
            file: path.to_string_lossy().into_owned(),
            line: finding.start.line,
            column: finding.display_column(),
            rule: finding.rule.name(),
            level: *level,
            message: &finding.message,
        }
    }
}

#[derive(Serialize)]
struct JsonError<'report> {
    file: String,
    message: &'report str,
}

impl<'report> JsonError<'report> {
    fn new(error: &'report FileError) -> Self {
        Self { file: error.path.to_string_lossy().into_owned(), message: &error.message }
    }
}
