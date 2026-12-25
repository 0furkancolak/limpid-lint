//! `limpid-lint init`: writes a settings file for a new project.

use std::fmt::Write as _;
use std::fs::File;
use std::io::{ErrorKind, Write};
use std::path::Path;

use crate::config::{DEFAULT_ALLOWED_STARTS, DEFAULT_FILE};
use crate::explain;
use crate::rules::Rule;

#[cfg(test)]
mod tests;

/// Never replaces an existing file.
pub fn create_settings(directory: &Path) -> Result<(), String> {
    let describe = |error: std::io::Error| match error.kind() {
        ErrorKind::AlreadyExists => format!("{DEFAULT_FILE} already exists"),
        _ => format!("{DEFAULT_FILE}: {error}"),
    };
    let mut file = File::create_new(directory.join(DEFAULT_FILE)).map_err(describe)?;
    file.write_all(settings().as_bytes()).map_err(describe)
}

/// A new project has no old findings to protect, so every rule is switched on.
fn settings() -> String {
    let mut text = "\
# Settings for limpid-lint. Rules that are switched on by default also run when their section
# is removed; the others run only while they are named here.

# Files to leave out, written like the lines of a .gitignore.
exclude = []
respect-gitignore = true
"
    .to_owned();
    for rule in Rule::ALL {
        let reason = explain::reason(rule);
        let sentence = reason.split_inclusive(". ").next().unwrap_or_default().trim_end();
        // Writing to a `String` cannot fail.
        let _ = write!(text, "\n# {sentence}\n[rules.{rule}]\n");
        let _ = writeln!(text, "enabled = true\nlevel = \"error\"");
        let _ = writeln!(text, "max = {}  # {}", rule.default_max(), rule.limit_meaning());
        let _ = writeln!(text, "include-tests = {}", rule.includes_tests_by_default());
        if rule == Rule::LongMethodChain {
            let _ = writeln!(text, "allowed-starts = {DEFAULT_ALLOWED_STARTS:?}");
        }
    }
    text.push_str(
        "
# Different settings for some of the files:
# [[overrides]]
# paths = [\"examples/\"]
# rules.magic-index = { level = \"warn\", max = 3 }
",
    );
    text
}
