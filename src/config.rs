//! Reads `limpid-lint.toml`: which rules run and with which threshold.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::discover::GitIgnored;
use crate::rules::{Rule, RuleOptions};
use crate::source;

#[cfg(test)]
mod tests;

pub const DEFAULT_FILE: &str = "limpid-lint.toml";

/// Builders read like a list of settings, however long they are.
pub const DEFAULT_ALLOWED_STARTS: [&str; 2] = ["Command::new", "builder"];

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Config {
    #[serde(default)]
    pub exclude: Vec<String>,
    respect_gitignore: Option<bool>,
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
    allowed_starts: Option<Vec<String>>,
}

impl Config {
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = source::read_limited(path).map_err(|error| format!("{}: {error}", path.display()))?;
        Self::parse(&text).map_err(|error| format!("{}: {error}", path.display()))
    }

    fn parse(text: &str) -> Result<Self, String> {
        let config: Self = toml::from_str(text).map_err(|error| error.to_string())?;
        for (rule, settings) in &config.rules {
            settings.check_allowed_starts(*rule)?;
        }
        Ok(config)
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

impl RuleSettings {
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
    let absolute = checked_path.canonicalize().or_else(|_| std::path::absolute(checked_path)).ok()?;
    absolute.ancestors().map(|directory| directory.join(DEFAULT_FILE)).find(|file| is_present(file))
}

/// Looks at a link itself: a dangling link is a mistake to report, not a missing file.
fn is_present(file: &Path) -> bool {
    file.symlink_metadata().is_ok()
}
