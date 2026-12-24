//! Turns command-line arguments into a [`Command`].

use std::ffi::OsString;
use std::path::PathBuf;

use crate::report::Format;
use crate::rules::Rule;

#[cfg(test)]
mod tests;

const OPTIONS_WITH_VALUE: [&str; 3] = ["--config", "--format", "--explain"];

#[derive(Debug, PartialEq)]
pub enum Command {
    Help,
    Version,
    Explain(Rule),
    Check(CheckOptions),
}

#[derive(Debug, Default, PartialEq)]
pub struct CheckOptions {
    /// `None` means "look for the default file near each path".
    pub config: Option<PathBuf>,
    pub format: Format,
    pub selection: Selection,
    pub paths: Vec<PathBuf>,
}

/// Which files below the given paths are checked.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Selection {
    #[default]
    All,
    /// Files staged in git, with their staged content.
    Changed,
}

pub fn parse(mut arguments: impl Iterator<Item = OsString>) -> Result<Command, String> {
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
            "--config" => {
                options.config = Some(value(name, inline_value, &mut arguments)?.into());
            }
            "--format" => {
                options.format = Format::from_name(&text_value(name, inline_value, &mut arguments)?)?;
            }
            "--changed" => options.selection = Selection::Changed,
            "--" => options.paths.extend(arguments.by_ref().map(PathBuf::from)),
            _ => return Err(format!("unknown option `{option}`, see --help")),
        }
    }

    if options.paths.is_empty() {
        options.paths.push(PathBuf::from("."));
    }
    Ok(Command::Check(options))
}

/// Splits `--config=FILE`. Options without a value stay whole, so `--changed=x` is refused.
fn split_option(option: &str) -> (&str, Option<&str>) {
    match option.split_once('=') {
        Some((name, value)) if OPTIONS_WITH_VALUE.contains(&name) => (name, Some(value)),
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
