//! Command-line checker for hard-to-read Rust patterns that Clippy does not report.

mod app;
mod cli;
mod config;
mod discover;
mod finding;
mod nesting;
mod rules;
mod silence;
mod source;
mod test_code;

use std::process::ExitCode;

use cli::Command;

fn main() -> ExitCode {
    let result = cli::parse(std::env::args_os().skip(1)).and_then(|command| match command {
        Command::Help => app::print_help(),
        Command::Version => app::print_version(),
        Command::Check(options) => app::check_on_large_stack(options),
    });

    match result {
        Ok(outcome) => outcome.exit_code(),
        Err(message) => {
            app::print_status(format_args!("error: {message}"));
            app::Outcome::Failed.exit_code()
        }
    }
}
