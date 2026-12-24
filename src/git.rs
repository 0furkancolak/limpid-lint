//! Reads the git index: the content that the next commit will contain.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::source;

#[cfg(test)]
mod tests;

/// Regular files; links and submodules have other modes.
const FILE_MODES: [&str; 2] = ["100644", "100755"];

const NEW_MODE_POSITION: usize = 1;

pub struct GitIndex {
    root: PathBuf,
    current_directory: PathBuf,
}

impl GitIndex {
    /// Opens the repository that contains the current directory.
    pub fn open() -> Result<Self, String> {
        let output = run_git(&["rev-parse".as_ref(), "--show-toplevel".as_ref()])?;
        let root = PathBuf::from(output.trim_end_matches(['\r', '\n']));
        let current_directory = std::env::current_dir().and_then(|directory| directory.canonicalize());
        let current_directory =
            current_directory.map_err(|error| format!("cannot find the current directory: {error}"))?;
        let root = root.canonicalize().map_err(|error| format!("{}: {error}", root.display()))?;
        Ok(Self { root, current_directory })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn display_path(&self, absolute: &Path) -> PathBuf {
        absolute.strip_prefix(&self.current_directory).unwrap_or(absolute).to_owned()
    }

    /// Added and modified files below `path`, relative to the root.
    pub fn changed_files(&self, path: &Path) -> Result<Vec<PathBuf>, String> {
        let options = "--literal-pathspecs diff --cached --raw -z --no-abbrev --no-renames --no-ext-diff";
        let mut arguments: Vec<&OsStr> = options.split(' ').map(OsStr::new).collect();
        arguments.extend(["--diff-filter=ACMT", "--"].map(OsStr::new));
        arguments.push(path.as_os_str());
        Ok(regular_files(&run_git(&arguments)?))
    }

    /// The staged content of a file, with the same limits as a file on disk.
    pub fn read(&self, absolute: &Path) -> Result<String, String> {
        let relative = absolute.strip_prefix(&self.root).map_err(|_| "not in the repository".to_owned())?;
        let mut object = OsStr::new(":").to_owned();
        object.push(relative);

        let mut child = Command::new("git")
            .args([OsStr::new("cat-file"), OsStr::new("blob"), &object])
            .current_dir(&self.root)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| format!("cannot run git: {error}"))?;
        // Taking the pipe out closes it after reading, so git stops even if the file is too large.
        let text = child.stdout.take().map(source::read_text);
        let status = child.wait().map_err(|error| format!("cannot run git: {error}"))?;
        match text {
            Some(Err(error)) => Err(error),
            Some(Ok(text)) if status.success() => Ok(text),
            _ => Err("not in the git index".to_owned()),
        }
    }
}

/// Reads records of the form `:old-mode new-mode old-id new-id status`, NUL, path, NUL.
fn regular_files(raw_diff: &str) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut fields = raw_diff.split('\0');
    while let (Some(description), Some(path)) = (fields.next(), fields.next()) {
        let new_mode = description.split(' ').nth(NEW_MODE_POSITION).unwrap_or_default();
        if FILE_MODES.contains(&new_mode) {
            files.push(PathBuf::from(path));
        }
    }
    files
}

fn run_git(arguments: &[&OsStr]) -> Result<String, String> {
    let output = Command::new("git").args(arguments).stdin(Stdio::null()).output();
    let output = output.map_err(|error| format!("cannot run git: {error}"))?;
    if !output.status.success() {
        return Err(format!("git: {}", String::from_utf8_lossy(&output.stderr).trim()));
    }
    // A name that is not UTF-8 is changed here; reading that file then fails with an error.
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}
