//! Paths in the form that other programs understand on every system.

use std::io;
use std::path::{Path, PathBuf};

#[cfg(test)]
mod tests;

/// The absolute path without links and with the letter case that is on the disk.
#[cfg(unix)]
pub fn canonicalize(path: &Path) -> io::Result<PathBuf> {
    path.canonicalize()
}

/// The absolute path without links and with the letter case that is on the disk.
///
/// Windows answers in its extended form, `\\?\C:\project`, which git does not accept and nobody
/// wants to read in a report.
#[cfg(windows)]
pub fn canonicalize(path: &Path) -> io::Result<PathBuf> {
    let extended = path.canonicalize()?;
    Ok(short_form(&extended).unwrap_or(extended))
}

#[cfg(windows)]
fn short_form(extended: &Path) -> Option<PathBuf> {
    let text = extended.to_str()?;
    if let Some(share) = text.strip_prefix(r"\\?\UNC\") {
        return Some(PathBuf::from(format!(r"\\{share}")));
    }
    text.strip_prefix(r"\\?\").map(PathBuf::from)
}

/// The path with `/` between directories, for git and for files that are shared between systems.
pub fn with_slashes(path: &Path) -> String {
    let text = path.to_string_lossy();
    // Elsewhere a backslash is a normal character in a file name.
    if cfg!(windows) { text.replace('\\', "/") } else { text.into_owned() }
}
