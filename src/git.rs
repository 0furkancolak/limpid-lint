//! Asks git which files changed, and for the content that the next commit will contain.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::paths;
use crate::source;

#[cfg(test)]
mod tests;

/// Regular files; links and submodules have other modes.
const FILE_MODES: [&str; 2] = ["100644", "100755"];

const NEW_MODE_POSITION: usize = 1;

#[derive(Clone)]
pub struct Repository {
    root: PathBuf,
    current_directory: PathBuf,
}

impl Repository {
    /// Opens the repository that contains the current directory.
    pub fn open() -> Result<Self, String> {
        let root = PathBuf::from(run_git_line(&["rev-parse", "--show-toplevel"])?);
        let current_directory = std::env::current_dir().and_then(|directory| paths::canonicalize(&directory));
        let current_directory =
            current_directory.map_err(|error| format!("cannot find the current directory: {error}"))?;
        let root = paths::canonicalize(&root).map_err(|error| format!("{}: {error}", root.display()))?;
        Ok(Self { root, current_directory })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn display_path(&self, absolute: &Path) -> PathBuf {
        absolute.strip_prefix(&self.current_directory).unwrap_or(absolute).to_owned()
    }

    /// The staged content of a file, with the same limits as a file on disk.
    pub fn read(&self, absolute: &Path) -> Result<String, String> {
        let relative = absolute.strip_prefix(&self.root).map_err(|_| "not in the repository".to_owned())?;
        let object = format!(":{}", paths::with_slashes(relative));

        let mut child = Command::new("git")
            .args(["cat-file", "blob", &object])
            .current_dir(&self.root)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| format!("cannot run git: {error}"))?;
        // Taking the pipe out closes it after reading, so git stops even if the file is too large.
        let text = child.stdout.take().map(|output| source::read_text(output, source::MAX_FILE_BYTES));
        let status = child.wait().map_err(|error| format!("cannot run git: {error}"))?;
        match text {
            Some(Err(error)) => Err(error),
            Some(Ok(text)) if status.success() => Ok(text),
            _ => Err("not in the git index".to_owned()),
        }
    }
}

/// Files that were added or modified, compared with some earlier state.
pub struct Changes {
    pub repository: Repository,
    comparison: Comparison,
}

enum Comparison {
    /// The index with the last commit.
    Staged,
    /// The files on disk with this commit.
    Since(String),
}

impl Changes {
    pub fn staged(repository: Repository) -> Self {
        Self { repository, comparison: Comparison::Staged }
    }

    /// Compares with the commit where the current branch left `reference`, so later work on the
    /// other branch does not count as a change.
    pub fn since(repository: Repository, reference: &str) -> Result<Self, String> {
        let commit = format!("{reference}^{{commit}}");
        let commit = run_git_line(&["rev-parse", "--verify", "--quiet", "--end-of-options", &commit])
            .map_err(|_| format!("git does not know the commit `{reference}`"))?;
        let base = run_git_line(&["merge-base", &commit, "HEAD"]).map_err(|_| {
            format!("`{reference}` and HEAD have no common commit here; a shallow clone needs more history")
        })?;
        Ok(Self { repository, comparison: Comparison::Since(base) })
    }

    /// Changed files below `path`, relative to the root of the repository.
    pub fn files(&self, path: &Path) -> Result<Vec<PathBuf>, String> {
        let options = "--literal-pathspecs diff --raw -z --no-abbrev --no-renames --no-ext-diff";
        let mut arguments: Vec<&OsStr> = options.split(' ').map(OsStr::new).collect();
        arguments.extend(["--diff-filter=ACMT", self.compared_with(), "--"].map(OsStr::new));
        let path = name_on_disk(path);
        arguments.push(path.as_os_str());
        Ok(regular_files(&run_git(&arguments)?))
    }

    /// Whether `path` is on disk, in the index or among the compared files. A deleted path is known,
    /// a misspelled one is not.
    pub fn know(&self, path: &Path) -> Result<bool, String> {
        if path.symlink_metadata().is_ok() {
            return Ok(true);
        }
        let list_index = ["--literal-pathspecs", "ls-files", "--cached", "--"];
        let list_differences =
            ["--literal-pathspecs", "diff", "--name-only", "--no-ext-diff", self.compared_with(), "--"];
        Ok(lists_any(&list_index, path)? || lists_any(&list_differences, path)?)
    }

    fn compared_with(&self) -> &str {
        match &self.comparison {
            Comparison::Staged => "--cached",
            Comparison::Since(commit) => commit,
        }
    }
}

/// Git compares names exactly, but macOS and Windows also open `src` as `SRC`; such a path would select
/// nothing and look clean. A link stays as it is, because git knows only the link itself.
fn name_on_disk(path: &Path) -> PathBuf {
    if path.is_symlink() {
        return path.to_owned();
    }
    // A staged file may be gone from the disk.
    paths::canonicalize(path).unwrap_or_else(|_| path.to_owned())
}

/// Reads records of the form `:old-mode new-mode old-id new-id status`, NUL, path, NUL.
fn regular_files(raw_diff: &str) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut fields = raw_diff.split('\0');
    while let (Some(description), Some(path)) = (fields.next(), fields.next()) {
        let new_mode = description.split(' ').nth(NEW_MODE_POSITION).unwrap_or_default();
        if FILE_MODES.contains(&new_mode) {
            // Git writes `/`; collecting the parts again gives the separator of this system.
            files.push(Path::new(path).components().collect());
        }
    }
    files
}

/// Whether a git command that lists files finds any below `path`.
fn lists_any(command: &[&str], path: &Path) -> Result<bool, String> {
    let mut arguments: Vec<&OsStr> = command.iter().map(OsStr::new).collect();
    arguments.push(path.as_os_str());
    Ok(!run_git(&arguments)?.is_empty())
}

fn run_git_line(arguments: &[&str]) -> Result<String, String> {
    let arguments: Vec<&OsStr> = arguments.iter().map(OsStr::new).collect();
    Ok(run_git(&arguments)?.trim_end_matches(['\r', '\n']).to_owned())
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
