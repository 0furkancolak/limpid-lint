//! Command-line checker for hard-to-read Rust patterns that Clippy does not report.

mod app;
mod baseline;
mod check;
mod checker;
mod cli;
mod comments;
mod completions;
mod config;
mod diff;
mod discover;
mod explain;
mod finding;
mod fix;
mod git;
mod help;
mod init;
mod nesting;
mod options;
mod output;
mod path_patterns;
mod paths;
mod project;
mod reader;
mod replace_file;
mod report;
mod rules;
mod silence;
mod source;
mod test_code;
mod test_files;
mod watch;

use std::process::ExitCode;

use cli::Command;

fn main() -> ExitCode {
    let result = cli::parse(std::env::args_os().skip(1)).and_then(|command| match command {
        Command::Help => app::print_help(),
        Command::Version => app::print_version(),
        Command::Explain(rule) => app::explain(rule),
        Command::Check(options) => app::run_on_large_stack(options),
        Command::Completions(shell) => app::print_completions(shell),
        Command::Init => app::init(),
    });

    match result {
        Ok(outcome) => outcome.exit_code(),
        Err(message) => {
            output::print_status(format_args!("error: {message}"));
            app::Outcome::Failed.exit_code()
        }
    }
}
