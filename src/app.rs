//! Runs the checks and prints the report.

use std::io::{self, BufWriter, ErrorKind, Write};
use std::path::Path;
use std::process::ExitCode;
use std::thread;

use crate::cli::CheckOptions;
use crate::config::{self, Config};
use crate::discover;
use crate::finding::Finding;
use crate::rules::Rule;
use crate::silence::Silences;
use crate::source;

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

fn check(options: &CheckOptions) -> Result<Outcome, String> {
    let config = Config::load(options.config.as_deref())?;
    let discovery = discover::rust_files(&options.paths);
    let mut errors = discovery.errors;
    let mut output = BufWriter::new(io::stdout().lock());
    let mut finding_count = 0;

    for path in &discovery.files {
        match check_file(path, &config) {
            Ok(findings) => {
                finding_count += findings.len();
                ignore_closed_pipe(print_findings(&mut output, path, &findings))?;
            }
            Err(error) => errors.push(format!("{}: {error}", path.display())),
        }
    }
    ignore_closed_pipe(output.flush())?;

    for error in &errors {
        eprintln!("error: {error}");
    }
    eprintln!("{} files checked, {finding_count} findings, {} errors", discovery.files.len(), errors.len());
    Ok(outcome(finding_count, errors.len()))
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

    let mut findings = Vec::new();
    for rule in Rule::ALL {
        if let Some(max) = config.limit(rule) {
            findings.extend(rule.check(&parsed.ast, max));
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

/// `readable-rust | head` closes our output early; that is not a failure.
fn ignore_closed_pipe(result: io::Result<()>) -> Result<(), String> {
    match result {
        Err(error) if error.kind() != ErrorKind::BrokenPipe => {
            Err(format!("cannot write the report: {error}"))
        }
        _ => Ok(()),
    }
}

pub fn print_help() -> Result<Outcome, String> {
    ignore_closed_pipe(write_help(&mut io::stdout().lock()))?;
    Ok(Outcome::Clean)
}

fn write_help(output: &mut impl Write) -> io::Result<()> {
    writeln!(output, "Finds hard-to-read Rust patterns that Clippy does not report.\n")?;
    writeln!(output, "Usage: readable-rust [--config FILE] [PATH]...\n")?;
    writeln!(output, "PATH is a file or a directory, the current directory by default.")?;
    writeln!(output, "Without --config, {} is read if it exists.\n", config::DEFAULT_FILE)?;
    writeln!(output, "Rules and their default `max`:")?;
    for rule in Rule::ALL {
        writeln!(output, "  {rule:<20}{:>3}  {}", rule.default_max(), rule.limit_meaning())?;
    }
    writeln!(output, "\nTo silence a rule: // readable-rust: allow(rule-name)")?;
    writeln!(output, "Exit code: 0 clean, 1 findings, 2 something could not be checked")
}
