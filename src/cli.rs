//! Turns command-line arguments into a [`Command`].

use std::ffi::OsString;
use std::path::PathBuf;

use crate::completions::Shell;
use crate::options;
use crate::report::Format;
use crate::rules::Rule;

#[cfg(test)]
mod tests;

#[derive(Debug, PartialEq)]
pub enum Command {
    Help,
    Version,
    Explain(Rule),
    Completions(Shell),
    Init,
    Check(CheckOptions),
}

#[derive(Debug, Default, PartialEq)]
pub struct CheckOptions {
    /// `None` means "look for the default file near each path".
    pub config: Option<PathBuf>,
    pub format: Format,
    pub selection: Selection,
    /// Known findings that are not reported again.
    pub baseline: Option<PathBuf>,
    pub action: Action,
    pub paths: Vec<PathBuf>,
}

/// Which files below the given paths are checked.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Selection {
    #[default]
    All,
    /// Files staged in git, with their staged content.
    Changed,
    /// Files that differ from where the branch left this git reference.
    Since(String),
}

/// What happens with the selected files.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Action {
    #[default]
    Report,
    Stats,
    Diff,
    Fix,
    Watch,
    WriteBaseline(PathBuf),
}

/// Only as the first argument; a directory with this name can be checked as `./init`.
const INIT: &str = "init";

pub fn parse(arguments: impl Iterator<Item = OsString>) -> Result<Command, String> {
    let mut arguments = arguments.peekable();
    if arguments.next_if(|argument| argument == INIT).is_some() {
        return match arguments.next() {
            None => Ok(Command::Init),
            Some(_) => Err(format!("`{INIT}` takes no further arguments; a path can be written `./{INIT}`")),
        };
    }

    let mut options = CheckOptions::default();
    while let Some(argument) = arguments.next() {
        let Some(option) = argument.to_str().filter(|text| text.starts_with('-')) else {
            options.paths.push(PathBuf::from(argument));
            continue;
        };
        let (name, inline_value) = split_option(option);
        match name {
            "-h" | "--help" => return Ok(Command::Help),
            "-V" | "--version" => return Ok(Command::Version),
            "--explain" => {
                let name = text_value(name, inline_value, &mut arguments)?;
                return Rule::from_name(&name).map(Command::Explain).ok_or_else(|| unknown_rule(&name));
            }
            "--completions" => {
                let name = text_value(name, inline_value, &mut arguments)?;
                return Shell::from_name(&name).map(Command::Completions);
            }
            "--config" => options.config = Some(value(name, inline_value, &mut arguments)?.into()),
            "--baseline" => options.baseline = Some(value(name, inline_value, &mut arguments)?.into()),
            "--format" => {
                options.format = Format::from_name(&text_value(name, inline_value, &mut arguments)?)?;
            }
            "--changed" => options.select(Selection::Changed)?,
            "--since" => options.select(Selection::Since(text_value(name, inline_value, &mut arguments)?))?,
            "--stats" => options.act(Action::Stats)?,
            "--diff" => options.act(Action::Diff)?,
            "--fix" => options.act(Action::Fix)?,
            "--watch" => options.act(Action::Watch)?,
            "--write-baseline" => {
                let file = value(name, inline_value, &mut arguments)?;
                options.act(Action::WriteBaseline(file.into()))?;
            }
            "--" => options.paths.extend(arguments.by_ref().map(PathBuf::from)),
            _ => return Err(format!("unknown option `{option}`, see --help")),
        }
    }

    options.check_combination()?;
    if options.paths.is_empty() {
        options.paths.push(PathBuf::from("."));
    }
    Ok(Command::Check(options))
}

impl CheckOptions {
    fn select(&mut self, selection: Selection) -> Result<(), String> {
        if self.selection != Selection::All && self.selection != selection {
            return Err("only one of --changed and --since can be used, and only once".to_owned());
        }
        self.selection = selection;
        Ok(())
    }

    fn act(&mut self, action: Action) -> Result<(), String> {
        if self.action != Action::Report && self.action != action {
            let actions = "--stats, --diff, --fix, --watch and --write-baseline";
            return Err(format!("only one of {actions} can be used"));
        }
        self.action = action;
        Ok(())
    }

    /// Refuses combinations in which one of the options would silently do nothing or do harm.
    fn check_combination(&self) -> Result<(), String> {
        let prints_findings = matches!(self.action, Action::Report | Action::Fix | Action::Watch);
        let is_for_people = matches!(self.format, Format::Auto | Format::Text | Format::Pretty);
        let uses_baseline = self.baseline.is_some();
        let problem = match self.action {
            Action::Fix | Action::Diff if self.selection == Selection::Changed => {
                "--fix and --diff work on the files on disk, not on the staged content of --changed"
            }
            Action::WriteBaseline(_) | Action::Watch if self.selection != Selection::All => {
                "--write-baseline and --watch need all files, without --changed or --since"
            }
            Action::WriteBaseline(_) | Action::Diff if uses_baseline => {
                "--baseline has no effect together with --write-baseline or --diff"
            }
            Action::Watch if !is_for_people => "--watch writes for people: only text and pretty are possible",
            _ if !prints_findings && self.format != Format::Auto => {
                "--format has no effect together with --stats, --diff or --write-baseline"
            }
            _ => return Ok(()),
        };
        Err(problem.to_owned())
    }
}

/// Splits `--config=FILE`. Options without a value stay whole, so `--changed=x` is refused.
fn split_option(option: &str) -> (&str, Option<&str>) {
    match option.split_once('=') {
        Some((name, value)) if options::takes_value(name) => (name, Some(value)),
        _ => (option, None),
    }
}

fn value(
    name: &str,
    inline_value: Option<&str>,
    arguments: &mut impl Iterator<Item = OsString>,
) -> Result<OsString, String> {
    let value = inline_value.map(OsString::from).or_else(|| arguments.next());
    value.filter(|value| !value.is_empty()).ok_or_else(|| format!("{name} needs a value"))
}

fn text_value(
    name: &str,
    inline_value: Option<&str>,
    arguments: &mut impl Iterator<Item = OsString>,
) -> Result<String, String> {
    let value = value(name, inline_value, arguments)?;
    value.into_string().map_err(|value| format!("{name} cannot be `{}`", value.display()))
}

fn unknown_rule(name: &str) -> String {
    let known = Rule::ALL.map(Rule::name).join(", ");
    format!("unknown rule `{name}`, expected one of: {known}")
}
