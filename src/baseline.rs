//! Findings that a project has accepted for now, so only new ones are reported.
//!
//! A finding is recognised by its file, its rule and the text of its line, not by the line
//! number: code added above it must not make it look new.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::paths;
use crate::replace_file;
use crate::report::ReportedFinding;
use crate::source;

#[cfg(test)]
mod tests;

const VERSION: u32 = 1;

/// An old project can have many thousand findings.
const MAX_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Fingerprint {
    file: String,
    rule: String,
    code: String,
}

pub struct Baseline {
    path: PathBuf,
    /// File names are stored relative to this directory, so the file works in every checkout.
    root: PathBuf,
    /// The same line can have, or be, the same problem several times.
    known: BTreeMap<Fingerprint, usize>,
    checked_files: BTreeSet<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Document {
    version: u32,
    findings: Vec<Entry>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    file: String,
    rule: String,
    code: String,
    count: usize,
}

impl Baseline {
    pub fn load(path: &Path) -> Result<Self, String> {
        let describe = |error: String| format!("{}: {error}", path.display());
        let text = source::read_file(path, MAX_BYTES).map_err(describe)?;
        let mut baseline = Self::empty(path)?;
        baseline.known = parse(&text).map_err(describe)?;
        Ok(baseline)
    }

    /// An empty list that can be saved to `path`. An existing file has to be a baseline, so a
    /// mistyped name does not destroy something else.
    pub fn create(path: &Path) -> Result<Self, String> {
        if path.symlink_metadata().is_ok() {
            Self::load(path).map_err(|error| format!("not replacing a file that is no baseline: {error}"))?;
        }
        Self::empty(path)
    }

    fn empty(path: &Path) -> Result<Self, String> {
        let parent = path.parent().filter(|parent| !parent.as_os_str().is_empty());
        let directory = parent.unwrap_or(Path::new("."));
        let root =
            paths::canonicalize(directory).map_err(|error| format!("{}: {error}", directory.display()))?;
        Ok(Self { path: path.to_owned(), root, known: BTreeMap::new(), checked_files: BTreeSet::new() })
    }

    pub fn add(&mut self, file: &Path, findings: &[ReportedFinding]) {
        for reported in findings {
            *self.known.entry(self.fingerprint(file, reported)).or_default() += 1;
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let entries = self.known.iter().map(|(fingerprint, &count)| {
            let Fingerprint { file, rule, code } = fingerprint.clone();
            Entry { file, rule, code, count }
        });
        let document = Document { version: VERSION, findings: entries.collect() };
        let text = serde_json::to_string_pretty(&document).map_err(|error| error.to_string())?;
        replace_file::replace(&self.path, &(text + "\n"))
            .map_err(|error| format!("{}: {error}", self.path.display()))
    }

    /// Removes known findings, each as often as it was accepted, and returns how many those were.
    pub fn hide_known(&mut self, file: &Path, findings: &mut Vec<ReportedFinding>) -> usize {
        self.checked_files.insert(self.relative_name(file));
        let count_before = findings.len();
        findings.retain(|reported| {
            let fingerprint = self.fingerprint(file, reported);
            match self.known.get_mut(&fingerprint) {
                Some(remaining) if *remaining > 0 => {
                    *remaining -= 1;
                    false
                }
                _ => true,
            }
        });
        count_before - findings.len()
    }

    /// Accepted findings that are gone. Files that were not checked cannot be judged.
    pub fn count_solved(&self) -> usize {
        let checked = self.known.iter().filter(|(known, _)| self.checked_files.contains(&known.file));
        checked.map(|(_, remaining)| remaining).sum()
    }

    fn fingerprint(&self, file: &Path, reported: &ReportedFinding) -> Fingerprint {
        Fingerprint {
            file: self.relative_name(file),
            rule: reported.finding.rule.name().to_owned(),
            code: reported.code.trim().to_owned(),
        }
    }

    fn relative_name(&self, file: &Path) -> String {
        paths::with_slashes(file.strip_prefix(&self.root).unwrap_or(file))
    }
}

fn parse(text: &str) -> Result<BTreeMap<Fingerprint, usize>, String> {
    let document: Document = serde_json::from_str(text).map_err(|error| error.to_string())?;
    if document.version != VERSION {
        return Err(format!("baseline version {} is not supported", document.version));
    }
    let entries = document.findings.into_iter();
    Ok(entries.map(|Entry { file, rule, code, count }| (Fingerprint { file, rule, code }, count)).collect())
}
