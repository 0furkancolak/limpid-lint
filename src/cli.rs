//! Turns command-line arguments into a [`Command`].

use std::ffi::OsString;
use std::path::PathBuf;

#[cfg(test)]
mod tests;

#[derive(Debug, PartialEq)]
pub enum Command {
    Help,
    Version,
    Check(CheckOptions),
}

#[derive(Debug, Default, PartialEq)]
pub struct CheckOptions {
    /// `None` means "look for the default file near each path".
    pub config: Option<PathBuf>,
    pub paths: Vec<PathBuf>,
}

pub fn parse(mut arguments: impl Iterator<Item = OsString>) -> Result<Command, String> {
    let mut options = CheckOptions::default();

    while let Some(argument) = arguments.next() {
        match argument.to_str() {
            Some("-h" | "--help") => return Ok(Command::Help),
            Some("-V" | "--version") => return Ok(Command::Version),
            Some("--config") => options.config = Some(config_path(arguments.next())?),
            Some("--") => {
                options.paths.extend(arguments.by_ref().map(PathBuf::from));
            }
            Some(option) if option.starts_with('-') => {
                let value = option.strip_prefix("--config=");
                let value = value.ok_or_else(|| format!("unknown option `{option}`, see --help"))?;
                options.config = Some(config_path(Some(value.into()))?);
            }
            _ => options.paths.push(PathBuf::from(argument)),
        }
    }

    if options.paths.is_empty() {
        options.paths.push(PathBuf::from("."));
    }
    Ok(Command::Check(options))
}

fn config_path(value: Option<OsString>) -> Result<PathBuf, String> {
    let path = value.filter(|path| !path.is_empty()).map(PathBuf::from);
    path.ok_or_else(|| "--config needs a file path".to_owned())
}
