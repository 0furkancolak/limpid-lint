//! Runs the checks and prints the report.

use std::collections::BTreeSet;
use std::fmt;
use std::io::{self, BufWriter, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::thread;

use crate::cli::{CheckOptions, Selection};
use crate::config::{self, Config};
use crate::discover::{self, Discovery};
use crate::exclusions::Exclusions;
use crate::explain;
use crate::finding::Finding;
use crate::git::GitIndex;
use crate::reader::Reader;
use crate::report::{FileError, Report};
use crate::rules::Rule;
use crate::silence::Silences;
use crate::source;
use crate::test_code::TestCode;
use crate::test_files::TestFiles;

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

/// The files below one path from the command line and the settings that apply to them.
struct Target {
    config: Config,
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
    Ok(outcome(report.findings.len(), report.errors.len()))
}

fn load_targets(options: &CheckOptions, reader: &Reader) -> Result<Vec<Target>, String> {
    let mut announced = BTreeSet::new();
    let mut targets = Vec::new();
    for path in &options.paths {
        let config_file = options.config.clone().or_else(|| config::find_file(path));
        let config = config_file.as_deref().map_or_else(|| Ok(Config::default()), Config::load)?;
        let exclusions = Exclusions::new(&exclusion_root(options, config_file.as_deref())?, &config.exclude)?;
        if let Some(file) = config_file
            && announced.insert(file.clone())
        {
            print_status(format_args!("settings: {}", file.display()));
        }
        let discovery = match reader {
            Reader::Disk => discover::rust_files(path, &exclusions, config.git_ignored()),
            Reader::Index(index) => discover::changed_rust_files(path, &exclusions, index)?,
        };
        targets.push(Target { config, discovery });
    }
    Ok(targets)
}

/// Patterns start from the project that the settings file belongs to. A file named with
/// `--config` may be shared by several projects, so there they start from the current directory.
fn exclusion_root(options: &CheckOptions, config_file: Option<&Path>) -> Result<PathBuf, String> {
    let project = config_file.filter(|_| options.config.is_none()).and_then(Path::parent);
    let root = project.unwrap_or(Path::new("."));
    root.canonicalize().map_err(|error| format!("{}: {error}", root.display()))
}

fn check_targets(targets: Vec<Target>, reader: &Reader) -> Report {
    let mut report = Report::default();
    let mut test_files = TestFiles::new(reader);
    let mut checked_files = BTreeSet::new();

    for Target { config, discovery } in targets {
        report.errors.extend(discovery.errors);
        for file in discovery.files {
            if !checked_files.insert(file.absolute.clone()) {
                continue;
            }
            match check_file(&file.absolute, &config, reader, &mut test_files) {
                Ok(findings) => {
                    report.findings.extend(findings.into_iter().map(|found| (file.display.clone(), found)));
                }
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
}

fn outcome(finding_count: usize, error_count: usize) -> Outcome {
    match (finding_count, error_count) {
        (0, 0) => Outcome::Clean,
        (_, 0) => Outcome::FoundProblems,
        _ => Outcome::Failed,
    }
}

fn check_file(
    path: &Path,
    config: &Config,
    reader: &Reader,
    test_files: &mut TestFiles<'_>,
) -> Result<Vec<Finding>, String> {
    let text = reader.read(path)?;
    let parsed = source::parse(&text)?;
    let silences = Silences::collect(&parsed)?;
    let test_code =
        if test_files.contain(path) { TestCode::WholeFile } else { TestCode::find(path, &parsed.ast) };
    let is_checked =
        |finding: &Finding| config.includes_tests(finding.rule) || !test_code.contains(finding.start);

    let mut findings = Vec::new();
    for rule in Rule::ALL {
        if let Some(options) = config.options(rule) {
            findings.extend(rule.check(&parsed.ast, &options));
        }
    }
    findings.retain(is_checked);

    if let Some(max) = config.limit(Rule::UnusedAllow) {
        let mut useless = silences.without_effect(&findings, |rule| config.limit(rule).is_some(), max);
        useless.retain(is_checked);
        findings.extend(useless);
    }
    findings.retain(|finding| !silences.covers(finding));
    findings.sort_by_key(|finding| (finding.start, finding.rule));
    Ok(findings)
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
    writeln!(output, "  --format FORMAT  text (default), json or github")?;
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
