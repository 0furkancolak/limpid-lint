//! Finds the Rust files below a path given on the command line.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use ignore::{DirEntry, WalkBuilder};

use crate::git::Changes;
use crate::path_patterns::PathPatterns;
use crate::paths;
use crate::report::FileError;

#[cfg(test)]
mod tests;

/// Files in a stable order, plus one error per path that could not be read.
#[derive(Debug, Default)]
pub struct Discovery {
    pub files: BTreeSet<SourceFile>,
    pub errors: Vec<FileError>,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct SourceFile {
    /// The path as the user would type it.
    pub display: PathBuf,
    pub absolute: PathBuf,
}

/// Whether files ignored by git are left out.
#[derive(Clone, Copy, PartialEq)]
pub enum GitIgnored {
    Skip,
    Check,
}

pub fn rust_files(path: &Path, exclusions: &PathPatterns, git_ignored: GitIgnored) -> Discovery {
    let mut discovery = Discovery::default();
    match paths::canonicalize(path) {
        Ok(absolute) if absolute.is_dir() => discovery.add_directory(path, &absolute, git_ignored),
        // A file named by the user is checked whatever its extension is.
        Ok(absolute) => discovery.add_file(path, absolute),
        Err(error) => discovery.add_error(path, &error.to_string()),
    }
    discovery.files.retain(|file| !exclusions.contain_file(&file.absolute));
    discovery
}

/// The changed Rust files below `path`.
pub fn changed_rust_files(
    path: &Path,
    exclusions: &PathPatterns,
    changes: &Changes,
) -> Result<Discovery, String> {
    let mut discovery = Discovery::default();
    if !changes.know(path)? {
        discovery.add_error(path, "neither on disk nor known to git");
        return Ok(discovery);
    }
    let repository = &changes.repository;
    for relative in changes.files(path)? {
        let is_skipped = relative.ancestors().skip(1).any(|directory| {
            !directory.as_os_str().is_empty() && is_skipped_directory(&repository.root().join(directory))
        });
        let absolute = repository.root().join(relative);
        if has_rust_name(&absolute) && !is_skipped && !exclusions.contain_file(&absolute) {
            let display = repository.display_path(&absolute);
            discovery.files.insert(SourceFile { display, absolute });
        }
    }
    Ok(discovery)
}

impl Discovery {
    fn add_directory(&mut self, directory: &Path, absolute: &Path, git_ignored: GitIgnored) {
        let respects_git = git_ignored == GitIgnored::Skip;
        let mut walk = WalkBuilder::new(directory);
        // Hidden directories are left out by `is_entered`; `.ignore` files belong to other tools.
        walk.hidden(false).ignore(false).filter_entry(is_entered);
        walk.git_ignore(respects_git).git_exclude(respects_git).git_global(respects_git);
        walk.ignore_case_insensitive(git_ignores_case(absolute));
        for entry in walk.build() {
            match entry {
                Ok(entry) if is_rust_file(&entry) => {
                    let inside = entry.path().strip_prefix(directory).unwrap_or(entry.path());
                    self.add_file(entry.path(), absolute.join(inside));
                }
                Ok(_) => {}
                Err(error) => self.add_error(directory, &error.to_string()),
            }
        }
    }

    fn add_file(&mut self, path: &Path, absolute: PathBuf) {
        let display = path.strip_prefix(".").unwrap_or(path).to_owned();
        self.files.insert(SourceFile { display, absolute });
    }

    fn add_error(&mut self, path: &Path, message: &str) {
        self.errors.push(FileError { path: path.to_owned(), message: message.to_owned() });
    }
}

/// The directory named by the user is entered even if it is hidden.
fn is_entered(entry: &DirEntry) -> bool {
    let is_directory = entry.file_type().is_some_and(|file_type| file_type.is_dir());
    entry.depth() == 0 || !is_directory || !is_skipped_directory(entry.path())
}

/// Links are not followed, so a link cycle cannot trap the walk.
fn is_rust_file(entry: &DirEntry) -> bool {
    entry.file_type().is_some_and(|file_type| file_type.is_file()) && has_rust_name(entry.path())
}

/// macOS keeps metadata in `._name.rs` next to `name.rs` on disks that cannot store it otherwise.
fn has_rust_name(path: &Path) -> bool {
    let is_metadata = path.file_name().is_some_and(|name| name.as_encoded_bytes().starts_with(b"._"));
    !is_metadata && path.extension().is_some_and(|extension| extension == "rs")
}

/// `git init` looks at the disk in the same way to decide whether patterns in `.gitignore` match
/// names in other letter case.
fn git_ignores_case(directory: &Path) -> bool {
    let repository = directory.ancestors().find(|ancestor| ancestor.join(".git").exists());
    repository.is_some_and(|repository| repository.join(".GIT").exists())
}

fn is_skipped_directory(path: &Path) -> bool {
    let Some(name) = path.file_name() else {
        return false;
    };
    let is_hidden = name.as_encoded_bytes().starts_with(b".");
    is_hidden || (name == "target" && path.with_file_name("Cargo.toml").exists())
}
