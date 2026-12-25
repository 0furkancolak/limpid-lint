//! Replaces the content of a file in one step, so an interruption never leaves half a file.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

pub fn replace(path: &Path, content: &str) -> io::Result<()> {
    // A link stays a link; the file it points to gets the new content.
    let path = path.canonicalize().unwrap_or_else(|_| path.to_owned());
    let name = path.file_name().ok_or(io::ErrorKind::InvalidInput)?;
    let mut temporary_name = std::ffi::OsString::from(".");
    temporary_name.push(name);
    temporary_name.push(format!(".limpid-lint-{}", std::process::id()));
    let temporary = path.with_file_name(temporary_name);

    let mut file = File::create_new(&temporary)?;
    let result = write_and_rename(&mut file, content, &temporary, &path);
    if result.is_err() {
        // The first error is the one worth reporting.
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn write_and_rename(file: &mut File, content: &str, temporary: &Path, path: &Path) -> io::Result<()> {
    if let Ok(metadata) = fs::metadata(path) {
        file.set_permissions(metadata.permissions())?;
    }
    file.write_all(content.as_bytes())?;
    file.sync_all()?;
    fs::rename(temporary, path)
}
