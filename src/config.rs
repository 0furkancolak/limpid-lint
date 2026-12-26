//! Reads `limpid-lint.toml`: which rules run and with which threshold.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::discover::GitIgnored;
use crate::paths;
use crate::rules::{Activation, Rule, RuleOptions};
use crate::source;

#[cfg(test)]
mod tests;

pub const DEFAULT_FILE: &str = "limpid-lint.toml";

/// Builders read like a list of settings, however long they are.
pub const DEFAULT_ALLOWED_STARTS: [&str; 2] = ["Command::new", "builder"];

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Config {
    #[serde(default)]
    pub exclude: Vec<String>,
    respect_gitignore: Option<bool>,
    #[serde(default)]
    rules: RuleTable,
    #[serde(default)]
    pub overrides: Vec<Override>,
}

pub type RuleTable = BTreeMap<Rule, RuleSettings>;

/// Different rule settings for some of the files.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Override {
    pub paths: Vec<String>,
    pub rules: RuleTable,
}

/// How much a finding of a rule matters.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Level {
    /// Reported, but the exit code stays 0.
    Warn,
    #[default]
    Error,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "kebab-case")]
pub struct RuleSettings {
    enabled: Option<bool>,
    level: Option<Level>,
    max: Option<usize>,
    include_tests: Option<bool>,
    allowed_starts: Option<Vec<String>>,
}

impl Config {
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = source::read_limited(path).map_err(|error| format!("{}: {error}", path.display()))?;
        Self::parse(&text).map_err(|error| format!("{}: {error}", path.display()))
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let config: Self = toml::from_str(text).map_err(|error| error.to_string())?;
        let tables = config.overrides.iter().map(|entry| &entry.rules).chain([&config.rules]);
        for (rule, settings) in tables.flatten() {
            settings.check_allowed_starts(*rule)?;
        }
        Ok(config)
    }

    /// Lets `rules` replace the settings they mention and keeps the others.
    pub fn apply(&mut self, rules: &RuleTable) {
        for (rule, settings) in rules {
            let current = self.rules.entry(*rule).or_default();
            *current = settings.clone().or(current);
        }
    }

    pub fn git_ignored(&self) -> GitIgnored {
        if self.respect_gitignore.unwrap_or(true) { GitIgnored::Skip } else { GitIgnored::Check }
    }

    /// The options of `rule`, or `None` when the rule is switched off.
    pub fn options(&self, rule: Rule) -> Option<RuleOptions> {
        let configured = self.rules.get(&rule).and_then(|settings| settings.allowed_starts.clone());
        let allowed_starts = configured.unwrap_or_else(|| DEFAULT_ALLOWED_STARTS.map(str::to_owned).to_vec());
        self.limit(rule).map(|max| RuleOptions { max, allowed_starts })
    }

    /// The threshold of `rule`, or `None` when the rule is switched off.
    pub fn limit(&self, rule: Rule) -> Option<usize> {
        let Some(settings) = self.rules.get(&rule) else {
            return (rule.activation() == Activation::Default).then_some(rule.default_max());
        };
        // Naming a rule in the file is a request for it.
        let enabled = settings.enabled.unwrap_or(true);
        enabled.then(|| settings.max.unwrap_or(rule.default_max()))
    }

    pub fn level(&self, rule: Rule) -> Level {
        self.rules.get(&rule).and_then(|settings| settings.level).unwrap_or_default()
    }

    pub fn includes_tests(&self, rule: Rule) -> bool {
        let setting = self.rules.get(&rule).and_then(|settings| settings.include_tests);
        setting.unwrap_or(rule.includes_tests_by_default())
    }
}

impl RuleSettings {
    /// Takes every value that is not set here from `other`.
    fn or(self, other: &Self) -> Self {
        Self {
            enabled: self.enabled.or(other.enabled),
            level: self.level.or(other.level),
            max: self.max.or(other.max),
            include_tests: self.include_tests.or(other.include_tests),
            allowed_starts: self.allowed_starts.or_else(|| other.allowed_starts.clone()),
        }
    }

    fn check_allowed_starts(&self, rule: Rule) -> Result<(), String> {
        let Some(starts) = &self.allowed_starts else {
            return Ok(());
        };
        if rule != Rule::LongMethodChain {
            return Err(format!("`allowed-starts` has no meaning for `{rule}`"));
        }
        match starts.iter().find(|start| syn::parse_str::<syn::Path>(start).is_err()) {
            Some(start) => Err(format!("`{start}` in `allowed-starts` is not a function name")),
            None => Ok(()),
        }
    }
}

/// The settings file for `checked_path`: the one in that directory or in the nearest one above it.
/// This way a project's own settings apply wherever the program is started from.
pub fn find_file(checked_path: &Path) -> Option<PathBuf> {
    // A path that does not exist is reported when its files are searched.
    let absolute = paths::canonicalize(checked_path).or_else(|_| std::path::absolute(checked_path)).ok()?;
    absolute.ancestors().map(|directory| directory.join(DEFAULT_FILE)).find(|file| is_present(file))
}

/// Looks at a link itself: a dangling link is a mistake to report, not a missing file.
fn is_present(file: &Path) -> bool {
    file.symlink_metadata().is_ok()
}
