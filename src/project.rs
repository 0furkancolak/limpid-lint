//! The settings that apply to one path from the command line.

use std::borrow::Cow;
use std::path::{Path, PathBuf};

use crate::config::{self, Config, RuleTable};
use crate::path_patterns::PathPatterns;
use crate::paths;

pub struct Project {
    /// `None` when there is no settings file and the defaults apply.
    pub config_file: Option<PathBuf>,
    pub config: Config,
    pub exclusions: PathPatterns,
    overrides: Vec<(PathPatterns, RuleTable)>,
}

impl Project {
    /// Loads the file given with `--config`, or else the nearest one in or above `path`.
    pub fn load(shared_config: Option<&Path>, path: &Path) -> Result<Self, String> {
        let config_file = shared_config.map(Path::to_owned).or_else(|| config::find_file(path));
        let mut config = config_file.as_deref().map_or_else(|| Ok(Config::default()), Config::load)?;

        // Patterns start from the project that the settings file belongs to. A file given with
        // `--config` may be shared by several projects, so there they start from the current one.
        let project = config_file.as_deref().filter(|_| shared_config.is_none()).and_then(Path::parent);
        let root = project.unwrap_or(Path::new("."));
        let root = paths::canonicalize(root).map_err(|error| format!("{}: {error}", root.display()))?;

        let exclusions = PathPatterns::new(&root, &config.exclude)?;
        let mut overrides = Vec::new();
        for entry in std::mem::take(&mut config.overrides) {
            overrides.push((PathPatterns::new(&root, &entry.paths)?, entry.rules));
        }
        Ok(Self { config_file, config, exclusions, overrides })
    }

    /// The settings for one file. When several overrides match, the last one wins.
    pub fn config_for(&self, absolute_path: &Path) -> Cow<'_, Config> {
        let mut config = Cow::Borrowed(&self.config);
        for (paths, rules) in &self.overrides {
            if paths.contain_file(absolute_path) {
                config.to_mut().apply(rules);
            }
        }
        config
    }
}
