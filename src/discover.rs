//! Finds the Rust files below the paths given on the command line.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[cfg(test)]
mod tests;

/// Files in a stable order, plus one message per path that could not be read.
#[derive(Debug, Default)]
pub struct Discovery {
    pub files: BTreeSet<PathBuf>,
    pub errors: Vec<String>,
}

pub fn rust_files(paths: &[PathBuf]) -> Discovery {
    let mut discovery = Discovery::default();
    for path in paths {
        discovery.add_argument(path);
    }
    discovery
}

impl Discovery {
    /// A file named by the user is checked whatever its extension is.
    fn add_argument(&mut self, path: &Path) {
        match fs::metadata(path) {
            Ok(metadata) if metadata.is_dir() => self.add_directory(path),
            Ok(_) => self.add_file(path),
            Err(error) => self.add_error(path, &error),
        }
    }

    fn add_directory(&mut self, directory: &Path) {
        // An explicit stack instead of recursion: directory depth is not under our control.
        let mut pending = vec![directory.to_owned()];
        while let Some(directory) = pending.pop() {
            match self.read_directory(&directory) {
                Ok(children) => pending.extend(children),
                Err(error) => self.add_error(&directory, &error),
            }
        }
    }

    /// Records the Rust files in `directory` and returns the subdirectories to visit.
    fn read_directory(&mut self, directory: &Path) -> io::Result<Vec<PathBuf>> {
        let mut children = Vec::new();
        for entry in fs::read_dir(directory)? {
            let entry = entry?;
            let path = entry.path();
            // This type does not follow symbolic links, so a link cycle cannot trap the walk.
            let file_type = entry.file_type()?;
            if file_type.is_dir() && !is_skipped_directory(&path) {
                children.push(path);
            } else if file_type.is_file() && has_rust_extension(&path) {
                self.add_file(&path);
            }
        }
        Ok(children)
    }

    fn add_file(&mut self, path: &Path) {
        self.files.insert(path.strip_prefix(".").unwrap_or(path).to_owned());
    }

    fn add_error(&mut self, path: &Path, error: &io::Error) {
        self.errors.push(format!("{}: {error}", path.display()));
    }
}

fn has_rust_extension(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "rs")
}

fn is_skipped_directory(path: &Path) -> bool {
    let Some(name) = path.file_name() else {
        return false;
    };
    let is_hidden = name.as_encoded_bytes().starts_with(b".");
    is_hidden || (name == "target" && path.with_file_name("Cargo.toml").exists())
}
