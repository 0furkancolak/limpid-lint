//! Path patterns from a settings file, written like the lines of a `.gitignore`.

use std::path::Path;

use ignore::gitignore::{Gitignore, GitignoreBuilder};

const IS_DIRECTORY: bool = false;

pub struct PathPatterns(Gitignore);

impl PathPatterns {
    /// `root` is the directory that patterns such as `/src/generated/` start from.
    pub fn new(root: &Path, patterns: &[String]) -> Result<Self, String> {
        let mut builder = GitignoreBuilder::new(root);
        for pattern in patterns {
            builder
                .add_line(None, pattern)
                .map_err(|error| format!("invalid path pattern `{pattern}`: {error}"))?;
        }
        builder.build().map(Self).map_err(|error| format!("invalid path patterns: {error}"))
    }

    pub fn contain_file(&self, absolute_path: &Path) -> bool {
        let Self(patterns) = self;
        absolute_path.starts_with(patterns.path())
            && patterns.matched_path_or_any_parents(absolute_path, IS_DIRECTORY).is_ignore()
    }
}
