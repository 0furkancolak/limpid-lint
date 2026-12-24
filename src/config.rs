//! Reads `limpid-lint.toml`: which rules run and with which threshold.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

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
#[serde(rename_all = "kebab-case")]
struct RuleSettings {
    enabled: Option<bool>,
    max: Option<usize>,
    include_tests: Option<bool>,
}

impl Config {
    pub fn load(path: &Path) -> Result<Self, String> {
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

    pub fn includes_tests(&self, rule: Rule) -> bool {
        let setting = self.rules.get(&rule).and_then(|settings| settings.include_tests);
        setting.unwrap_or(rule.includes_tests_by_default())
    }
}

/// The settings file for `checked_path`: the one in that directory or in the nearest one above it.
/// This way a project's own settings apply wherever the program is started from.
pub fn find_file(checked_path: &Path) -> Option<PathBuf> {
    // A path that does not exist is reported when its files are searched.
    let absolute = checked_path.canonicalize().ok()?;
    absolute.ancestors().map(|directory| directory.join(DEFAULT_FILE)).find(|file| is_present(file))
}

/// Looks at a link itself: a dangling link is a mistake to report, not a missing file.
fn is_present(file: &Path) -> bool {
    file.symlink_metadata().is_ok()
}
