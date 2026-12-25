//! Runs the checks and prints the report.

use std::collections::BTreeSet;
use std::fmt;
use std::io::{self, BufWriter, ErrorKind, Write};
use std::process::ExitCode;
use std::thread;

use crate::checker::Checker;
use crate::cli::{CheckOptions, Selection};
use crate::config::{self, Level};
use crate::discover::{self, Discovery};
use crate::explain;
use crate::git::GitIndex;
use crate::project::Project;
use crate::reader::Reader;
use crate::report::{FileError, Report};
use crate::rules::Rule;

/// Parsing recurses into nested code; the default 8 MiB is too little for generated files.
/// The system only provides the pages that are really touched.
const STACK_BYTES: usize = 512 * 1024 * 1024;

const FINDINGS_EXIT_CODE: u8 = 1;
const FAILURE_EXIT_CODE: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outcome {
    Clean,
    FoundProblems,
    /// Something could not be checked, so "clean" cannot be claimed.
    Failed,
}

impl Outcome {
    pub fn exit_code(self) -> ExitCode {
        match self {
            Self::Clean => ExitCode::SUCCESS,
            Self::FoundProblems => ExitCode::from(FINDINGS_EXIT_CODE),
            Self::Failed => ExitCode::from(FAILURE_EXIT_CODE),
        }
    }
}

pub fn check_on_large_stack(options: CheckOptions) -> Result<Outcome, String> {
    let worker = thread::Builder::new()
        .stack_size(STACK_BYTES)
        .spawn(move || check(&options))
        .map_err(|error| format!("cannot start the worker thread: {error}"))?;
    worker.join().unwrap_or_else(|_| Err("the check stopped unexpectedly".to_owned()))
}

/// One path from the command line: the settings that apply to it and the files below it.
struct Target {
    project: Project,
    discovery: Discovery,
}

fn check(options: &CheckOptions) -> Result<Outcome, String> {
    let reader = match options.selection {
        Selection::All => Reader::Disk,
        Selection::Changed => Reader::Index(GitIndex::open()?),
    };
    // All settings are read first, so a broken file stops the run before anything is checked.
    let targets = load_targets(options, &reader)?;
    let report = check_targets(targets, &reader);

    let mut output = BufWriter::new(io::stdout().lock());
    ignore_closed_pipe(report.write(&mut output, options.format).and_then(|()| output.flush()))?;
    print_summary(&report);
    Ok(outcome(&report))
}

fn load_targets(options: &CheckOptions, reader: &Reader) -> Result<Vec<Target>, String> {
    let mut announced = BTreeSet::new();
    let mut targets = Vec::new();
    for path in &options.paths {
        let project = Project::load(options.config.as_deref(), path)?;
        if let Some(file) = &project.config_file
            && announced.insert(file.clone())
        {
            print_status(format_args!("settings: {}", file.display()));
        }
        let discovery = match reader {
            Reader::Disk => discover::rust_files(path, &project.exclusions, project.config.git_ignored()),
            Reader::Index(index) => discover::changed_rust_files(path, &project.exclusions, index)?,
        };
        targets.push(Target { project, discovery });
    }
    Ok(targets)
}

fn check_targets(targets: Vec<Target>, reader: &Reader) -> Report {
    let mut report = Report::default();
    let mut checker = Checker::new(reader);
    let mut checked_files = BTreeSet::new();

    for Target { project, discovery } in targets {
        report.errors.extend(discovery.errors);
        for file in discovery.files {
            if !checked_files.insert(file.absolute.clone()) {
                continue;
            }
            match checker.check(&file.absolute, &file.display, &project.config_for(&file.absolute)) {
                Ok(findings) => report.findings.extend(findings),
                Err(message) => report.errors.push(FileError { path: file.display, message }),
            }
        }
    }
    report.files_checked = checked_files.len();
    report
}

fn print_summary(report: &Report) {
    for error in &report.errors {
        print_status(format_args!("error: {}: {}", error.path.display(), error.message));
    }
    print_status(format_args!(
        "{} files checked, {} findings, {} errors",
        report.files_checked,
        report.findings.len(),
        report.errors.len()
    ));
    let warnings = report.findings.iter().filter(|reported| reported.level == Level::Warn).count();
    if warnings > 0 {
        print_status(format_args!("{warnings} of the findings are warnings"));
    }
}

fn outcome(report: &Report) -> Outcome {
    if !report.errors.is_empty() {
        Outcome::Failed
    } else if report.findings.iter().any(|reported| reported.level == Level::Error) {
        Outcome::FoundProblems
    } else {
        Outcome::Clean
    }
}

/// `limpid-lint | head` closes our output early; that is not a failure.
fn ignore_closed_pipe(result: io::Result<()>) -> Result<(), String> {
    match result {
        Err(error) if error.kind() != ErrorKind::BrokenPipe => {
            Err(format!("cannot write the report: {error}"))
        }
        _ => Ok(()),
    }
}

/// Writes a line to stderr. `eprintln!` would panic when stderr is closed or full; the exit code
/// still tells the result, so a lost status line is not worth stopping for.
pub fn print_status(line: fmt::Arguments<'_>) {
    let _ = writeln!(io::stderr(), "{line}");
}

pub fn print_help() -> Result<Outcome, String> {
    ignore_closed_pipe(write_help(&mut io::stdout().lock()))?;
    Ok(Outcome::Clean)
}

pub fn explain(rule: Rule) -> Result<Outcome, String> {
    ignore_closed_pipe(explain::write(&mut io::stdout().lock(), rule))?;
    Ok(Outcome::Clean)
}

pub fn print_version() -> Result<Outcome, String> {
    let version = concat!(env!("CARGO_PKG_NAME"), " ", env!("CARGO_PKG_VERSION"));
    ignore_closed_pipe(writeln!(io::stdout().lock(), "{version}"))?;
    Ok(Outcome::Clean)
}

fn write_help(output: &mut impl Write) -> io::Result<()> {
    writeln!(output, "Finds hard-to-read Rust patterns that Clippy does not report.\n")?;
    writeln!(output, "Usage: limpid-lint [OPTION]... [PATH]...\n")?;
    writeln!(output, "PATH is a file or a directory, the current directory by default.\n")?;
    writeln!(output, "Options:")?;
    writeln!(output, "  --config FILE    use FILE instead of the nearest {}", config::DEFAULT_FILE)?;
    writeln!(output, "  --changed        check only files staged in git, with their staged content")?;
    writeln!(
        output,
        "  --format FORMAT  text, json, github, sarif or pretty; the default is pretty at a terminal and text elsewhere"
    )?;
    writeln!(output, "  --explain RULE   say why a rule exists and how to set it")?;
    writeln!(output, "  -h, --help       print this text")?;
    writeln!(output, "  -V, --version    print the version\n")?;
    writeln!(output, "Rules and their default `max`:")?;
    for rule in Rule::ALL {
        writeln!(output, "  {rule:<20}{:>3}  {}", rule.default_max(), rule.limit_meaning())?;
    }
    writeln!(output, "\nmagic-index skips test code unless the settings say `include-tests = true`.")?;
    writeln!(output, "To silence a rule: // limpid-lint: allow(rule-name)")?;
    writeln!(output, "Exit code: 0 clean, 1 findings, 2 something could not be checked")
}
