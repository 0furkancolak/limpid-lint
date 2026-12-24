//! Runs the checks and prints the report.

use std::collections::BTreeSet;
use std::fmt;
use std::io::{self, BufWriter, ErrorKind, Write};
use std::path::Path;
use std::process::ExitCode;
use std::thread;

use crate::cli::CheckOptions;
use crate::config::{self, Config};
use crate::discover::{self, Discovery};
use crate::finding::Finding;
use crate::rules::Rule;
use crate::silence::Silences;
use crate::source;
use crate::test_code::TestCode;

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
    // All settings are read first, so a broken file stops the run before anything is printed.
    let targets = load_targets(options)?;
    let mut output = BufWriter::new(io::stdout().lock());
    let mut checked_files = BTreeSet::new();
    let mut errors = Vec::new();
    let mut finding_count = 0;

    for Target { config, discovery } in targets {
        errors.extend(discovery.errors);
        for path in discovery.files {
            if checked_files.contains(&path) {
                continue;
            }
            match check_file(&path, &config) {
                Ok(findings) => {
                    finding_count += findings.len();
                    ignore_closed_pipe(print_findings(&mut output, &path, &findings))?;
                }
                Err(error) => errors.push(format!("{}: {error}", path.display())),
            }
            checked_files.insert(path);
        }
    }
    ignore_closed_pipe(output.flush())?;

    for error in &errors {
        print_status(format_args!("error: {error}"));
    }
    print_status(format_args!(
        "{} files checked, {finding_count} findings, {} errors",
        checked_files.len(),
        errors.len()
    ));
    Ok(outcome(finding_count, errors.len()))
}

fn load_targets(options: &CheckOptions) -> Result<Vec<Target>, String> {
    let mut announced = BTreeSet::new();
    let mut targets = Vec::new();
    for path in &options.paths {
        let config_file = options.config.clone().or_else(|| config::find_file(path));
        let config = config_file.as_deref().map_or_else(|| Ok(Config::default()), Config::load)?;
        if let Some(file) = config_file
            && announced.insert(file.clone())
        {
            print_status(format_args!("settings: {}", file.display()));
        }
        targets.push(Target { config, discovery: discover::rust_files(path) });
    }
    Ok(targets)
}

fn outcome(finding_count: usize, error_count: usize) -> Outcome {
    match (finding_count, error_count) {
        (0, 0) => Outcome::Clean,
        (_, 0) => Outcome::FoundProblems,
        _ => Outcome::Failed,
    }
}

fn check_file(path: &Path, config: &Config) -> Result<Vec<Finding>, String> {
    let text = source::read_limited(path)?;
    let parsed = source::parse(&text)?;
    let silences = Silences::collect(&parsed)?;

    let test_code = TestCode::find(path, &parsed.ast);

    let mut findings = Vec::new();
    for rule in Rule::ALL {
        if let Some(max) = config.limit(rule) {
            let mut found = rule.check(&parsed.ast, max);
            if !config.includes_tests(rule) {
                found.retain(|finding| !test_code.contains(finding.start));
            }
            findings.extend(found);
        }
    }
    findings.retain(|finding| !silences.covers(finding));
    findings.sort_by_key(|finding| (finding.start, finding.rule));
    Ok(findings)
}

fn print_findings(output: &mut impl Write, path: &Path, findings: &[Finding]) -> io::Result<()> {
    for finding in findings {
        let line = finding.start.line;
        let column = finding.display_column();
        writeln!(output, "{}:{line}:{column}: {}: {}", path.display(), finding.rule, finding.message)?;
    }
    Ok(())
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

pub fn print_version() -> Result<Outcome, String> {
    let version = concat!(env!("CARGO_PKG_NAME"), " ", env!("CARGO_PKG_VERSION"));
    ignore_closed_pipe(writeln!(io::stdout().lock(), "{version}"))?;
    Ok(Outcome::Clean)
}

fn write_help(output: &mut impl Write) -> io::Result<()> {
    writeln!(output, "Finds hard-to-read Rust patterns that Clippy does not report.\n")?;
    writeln!(output, "Usage: limpid-lint [--config FILE] [PATH]...")?;
    writeln!(output, "       limpid-lint --help | --version\n")?;
    writeln!(output, "PATH is a file or a directory, the current directory by default.")?;
    writeln!(
        output,
        "Without --config, the nearest {} in or above each PATH is used.\n",
        config::DEFAULT_FILE
    )?;
    writeln!(output, "Rules and their default `max`:")?;
    for rule in Rule::ALL {
        writeln!(output, "  {rule:<20}{:>3}  {}", rule.default_max(), rule.limit_meaning())?;
    }
    writeln!(output, "\nmagic-index skips test code unless the settings say `include-tests = true`.")?;
    writeln!(output, "To silence a rule: // limpid-lint: allow(rule-name)")?;
    writeln!(output, "Exit code: 0 clean, 1 findings, 2 something could not be checked")
}
