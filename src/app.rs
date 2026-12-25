//! Carries out what the command line asks for.

use std::process::ExitCode;
use std::thread;

use crate::baseline::Baseline;
use crate::check::{self, Origin, Target};
use crate::checker::Checker;
use crate::cli::{Action, CheckOptions};
use crate::completions::Shell;
use crate::config::{DEFAULT_FILE, Level};
use crate::output::{Reading, print, print_status};
use crate::report::{FileError, Report};
use crate::rules::Rule;
use crate::{diff, explain, fix, help, init, replace_file, watch};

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

pub fn run_on_large_stack(options: CheckOptions) -> Result<Outcome, String> {
    let worker = thread::Builder::new()
        .stack_size(STACK_BYTES)
        .spawn(move || run(&options))
        .map_err(|error| format!("cannot start the worker thread: {error}"))?;
    worker.join().unwrap_or_else(|_| Err("the check stopped unexpectedly".to_owned()))
}

fn run(options: &CheckOptions) -> Result<Outcome, String> {
    if options.action == Action::Watch {
        return watch::run(options).map(|()| Outcome::Clean);
    }

    // All settings are read first, so a broken file stops the run before anything is checked.
    let origin = Origin::open(&options.selection)?;
    let targets = check::load_targets(options, &origin)?;
    let baseline = baseline(options)?;
    match &options.action {
        Action::Diff => return show_fixes(&origin, &targets),
        Action::WriteBaseline(path) => return write_baseline(Baseline::create(path)?, &origin, &targets),
        Action::Fix => apply_fixes(&origin, &targets),
        Action::Report | Action::Stats | Action::Watch => {}
    }
    Ok(check_and_print(options, &origin, &targets, baseline)?.outcome)
}

pub fn baseline(options: &CheckOptions) -> Result<Option<Baseline>, String> {
    options.baseline.as_deref().map(Baseline::load).transpose()
}

pub struct Printed {
    pub outcome: Outcome,
    pub reading: Reading,
}

pub fn check_and_print(
    options: &CheckOptions,
    origin: &Origin,
    targets: &[Target],
    mut baseline: Option<Baseline>,
) -> Result<Printed, String> {
    check::announce_settings(targets);
    let report = check::check_targets(targets, &origin.reader, baseline.as_mut());
    let reading = print(|output| match options.action {
        Action::Stats => report.write_stats(output),
        _ => report.write(output, options.format),
    })?;
    print_summary(&report);
    if let Some(baseline) = baseline {
        print_baseline_summary(&report, &baseline);
    }
    Ok(Printed { outcome: outcome(&report), reading })
}

fn print_summary(report: &Report) {
    print_errors(&report.errors);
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

fn print_errors(errors: &[FileError]) {
    for error in errors {
        print_status(format_args!("error: {}: {}", error.path.display(), error.message));
    }
}

fn print_baseline_summary(report: &Report, baseline: &Baseline) {
    print_status(format_args!("{} known findings hidden by the baseline", report.known_findings));
    let solved = baseline.count_solved();
    if solved > 0 {
        print_status(format_args!("{solved} findings in the baseline are solved; it can be written again"));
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

fn write_baseline(mut baseline: Baseline, origin: &Origin, targets: &[Target]) -> Result<Outcome, String> {
    check::announce_settings(targets);
    let mut errors = check::discovery_errors(targets);
    let mut checker = Checker::new(&origin.reader);
    let mut count = 0;
    for (project, file) in check::distinct_files(targets) {
        match checker.check(&file.absolute, &file.display, &project.config_for(&file.absolute)) {
            Ok(findings) => {
                count += findings.len();
                baseline.add(&file.absolute, &findings);
            }
            Err(message) => errors.push(FileError { path: file.display.clone(), message }),
        }
    }
    print_errors(&errors);
    if !errors.is_empty() {
        return Err("the baseline was not written, because it would be incomplete".to_owned());
    }
    baseline.save()?;
    print_status(format_args!("{count} findings written to the baseline"));
    Ok(Outcome::Clean)
}

/// Writes the diff of all fixes; the exit code says whether there are any.
fn show_fixes(origin: &Origin, targets: &[Target]) -> Result<Outcome, String> {
    let mut errors = check::discovery_errors(targets);
    let mut checker = Checker::new(&origin.reader);
    let mut fixed_files = 0;
    for (project, file) in check::distinct_files(targets) {
        let text = origin.reader.read(&file.absolute);
        let config = project.config_for(&file.absolute);
        let result = text.and_then(|text| {
            let Some(lines) = checker.fix(&file.absolute, &text, &config)? else {
                return Ok(());
            };
            fixed_files += 1;
            print(|output| diff::write(output, &file.display, &lines)).map(|_| ())
        });
        if let Err(message) = result {
            errors.push(FileError { path: file.display.clone(), message });
        }
    }
    print_errors(&errors);
    print_status(format_args!("{fixed_files} files would change"));
    Ok(match (errors.is_empty(), fixed_files) {
        (false, _) => Outcome::Failed,
        (true, 0) => Outcome::Clean,
        (true, _) => Outcome::FoundProblems,
    })
}

/// Files that cannot be read or parsed are reported by the check that follows.
fn apply_fixes(origin: &Origin, targets: &[Target]) {
    let mut checker = Checker::new(&origin.reader);
    let mut fixed_files = 0;
    for (project, file) in check::distinct_files(targets) {
        let Ok(text) = origin.reader.read(&file.absolute) else {
            continue;
        };
        let Ok(Some(lines)) = checker.fix(&file.absolute, &text, &project.config_for(&file.absolute)) else {
            continue;
        };
        match replace_file::replace(&file.absolute, &fix::new_text(&lines)) {
            Ok(()) => fixed_files += 1,
            Err(error) => print_status(format_args!("cannot fix {}: {error}", file.display.display())),
        }
    }
    print_status(format_args!("{fixed_files} files fixed"));
}

pub fn print_help() -> Result<Outcome, String> {
    print(help::write).map(|_| Outcome::Clean)
}

pub fn explain(rule: Rule) -> Result<Outcome, String> {
    print(|output| explain::write(output, rule)).map(|_| Outcome::Clean)
}

pub fn print_version() -> Result<Outcome, String> {
    use std::io::Write;
    let version = concat!(env!("CARGO_PKG_NAME"), " ", env!("CARGO_PKG_VERSION"));
    print(|output| writeln!(output, "{version}")).map(|_| Outcome::Clean)
}

pub fn print_completions(shell: Shell) -> Result<Outcome, String> {
    print(|output| shell.write_script(output)).map(|_| Outcome::Clean)
}

pub fn init() -> Result<Outcome, String> {
    init::create_settings(".".as_ref())?;
    print_status(format_args!("{DEFAULT_FILE} written"));
    Ok(Outcome::Clean)
}
