//! Reads `limpid-lint.toml`: which rules run and with which threshold.

use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::Path;

use serde::Deserialize;

use crate::rules::Rule;
use crate::source;

#[cfg(test)]
mod tests;

pub const DEFAULT_FILE: &str = "limpid-lint.toml";

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default)]
    rules: BTreeMap<Rule, RuleSettings>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct RuleSettings {
    enabled: Option<bool>,
    max: Option<usize>,
}

impl Config {
    /// An explicitly named file must exist; the default file is optional.
    pub fn load(explicit: Option<&Path>) -> Result<Self, String> {
        let path = explicit.unwrap_or(Path::new(DEFAULT_FILE));
        // Looks at the link itself: a dangling link is a mistake, not a missing file.
        if explicit.is_none() && is_missing(path) {
            return Ok(Self::default());
        }
        let text = source::read_limited(path).map_err(|error| format!("{}: {error}", path.display()))?;
        Self::parse(&text).map_err(|error| format!("{}: {error}", path.display()))
    }

    fn parse(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }

    /// The threshold of `rule`, or `None` when the rule is switched off.
    pub fn limit(&self, rule: Rule) -> Option<usize> {
        let Some(settings) = self.rules.get(&rule) else {
            return Some(rule.default_max());
        };
        let enabled = settings.enabled.unwrap_or(true);
        enabled.then(|| settings.max.unwrap_or(rule.default_max()))
    }
}

fn is_missing(path: &Path) -> bool {
    path.symlink_metadata().is_err_and(|error| error.kind() == ErrorKind::NotFound)
}
