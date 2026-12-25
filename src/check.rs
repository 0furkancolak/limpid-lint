//! Collects the files to check and runs the rules on them.

use std::collections::BTreeSet;

use crate::baseline::Baseline;
use crate::checker::Checker;
use crate::cli::{CheckOptions, Selection};
use crate::discover::{self, Discovery, SourceFile};
use crate::git::{Changes, Repository};
use crate::output::print_status;
use crate::project::Project;
use crate::reader::Reader;
use crate::report::{FileError, Report};

/// Which files are checked and where their content comes from.
pub struct Origin {
    pub reader: Reader,
    /// `None` for every file, not only the changed ones.
    changes: Option<Changes>,
}

impl Origin {
    pub fn open(selection: &Selection) -> Result<Self, String> {
        match selection {
            Selection::All => Ok(Self { reader: Reader::Disk, changes: None }),
            Selection::Changed => {
                let repository = Repository::open()?;
                let changes = Some(Changes::staged(repository.clone()));
                Ok(Self { reader: Reader::Index(repository), changes })
            }
            Selection::Since(reference) => {
                let changes = Some(Changes::since(Repository::open()?, reference)?);
                Ok(Self { reader: Reader::Disk, changes })
            }
        }
    }
}

/// One path from the command line: the settings that apply to it and the files below it.
pub struct Target {
    pub project: Project,
    pub discovery: Discovery,
}

pub fn load_targets(options: &CheckOptions, origin: &Origin) -> Result<Vec<Target>, String> {
    let mut targets = Vec::new();
    for path in &options.paths {
        let project = Project::load(options.config.as_deref(), path)?;
        let discovery = match &origin.changes {
            None => discover::rust_files(path, &project.exclusions, project.config.git_ignored()),
            Some(changes) => discover::changed_rust_files(path, &project.exclusions, changes)?,
        };
        targets.push(Target { project, discovery });
    }
    Ok(targets)
}

pub fn announce_settings(targets: &[Target]) {
    let files: BTreeSet<_> =
        targets.iter().filter_map(|target| target.project.config_file.as_deref()).collect();
    for file in files {
        print_status(format_args!("settings: {}", file.display()));
    }
}

/// Every file once, even if several of the given paths contain it.
pub fn distinct_files(targets: &[Target]) -> Vec<(&Project, &SourceFile)> {
    let mut seen = BTreeSet::new();
    let files =
        targets.iter().flat_map(|target| target.discovery.files.iter().map(|file| (&target.project, file)));
    files.filter(|(_, file)| seen.insert(&file.absolute)).collect()
}

pub fn discovery_errors(targets: &[Target]) -> Vec<FileError> {
    targets.iter().flat_map(|target| target.discovery.errors.iter().cloned()).collect()
}

/// Findings that `baseline` lists are only counted.
pub fn check_targets(targets: &[Target], reader: &Reader, mut baseline: Option<&mut Baseline>) -> Report {
    let mut report = Report { errors: discovery_errors(targets), ..Report::default() };
    let mut checker = Checker::new(reader);
    for (project, file) in distinct_files(targets) {
        report.files_checked += 1;
        match checker.check(&file.absolute, &file.display, &project.config_for(&file.absolute)) {
            Ok(mut findings) => {
                if let Some(baseline) = &mut baseline {
                    report.known_findings += baseline.hide_known(&file.absolute, &mut findings);
                }
                report.findings.extend(findings);
            }
            Err(message) => report.errors.push(FileError { path: file.display.clone(), message }),
        }
    }
    report
}
