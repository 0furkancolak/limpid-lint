//! Prints changed lines as a unified diff, which `git apply` and `patch` understand.

use std::io::{self, Write};
use std::ops::Range;
use std::path::Path;

use crate::fix::{Change, Line};
use crate::paths;

#[cfg(test)]
mod tests;

const CONTEXT: usize = 3;

pub fn write(output: &mut impl Write, path: &Path, lines: &[Line<'_>]) -> io::Result<()> {
    writeln!(output, "--- a/{0}\n+++ b/{0}", paths::with_slashes(path))?;
    let mut deleted_before = 0;
    let mut position = 0;
    for hunk in hunks(lines) {
        deleted_before += count_deleted(&lines[position..hunk.start]);
        let new_start = hunk.start - deleted_before;
        position = hunk.start;
        write_hunk(output, &lines[hunk.clone()], hunk.start, new_start)?;
    }
    Ok(())
}

/// Ranges of lines around the changes; ranges that would touch are joined.
fn hunks(lines: &[Line<'_>]) -> Vec<Range<usize>> {
    let mut hunks: Vec<Range<usize>> = Vec::new();
    for (index, _) in lines.iter().enumerate().filter(|(_, line)| line.change != Change::Keep) {
        let start = index.saturating_sub(CONTEXT);
        let end = (index + CONTEXT + 1).min(lines.len());
        match hunks.last_mut() {
            Some(last) if start <= last.end => last.end = end,
            _ => hunks.push(start..end),
        }
    }
    hunks
}

fn count_deleted(lines: &[Line<'_>]) -> usize {
    lines.iter().filter(|line| line.change == Change::Delete).count()
}

/// `old_start` and `new_start` count from zero.
fn write_hunk(
    output: &mut impl Write,
    lines: &[Line<'_>],
    old_start: usize,
    new_start: usize,
) -> io::Result<()> {
    let old_length = lines.len();
    let new_length = old_length - count_deleted(lines);
    // The format names the line before an empty range, and the first line of any other.
    let new_start = if new_length == 0 { new_start } else { new_start + 1 };
    writeln!(output, "@@ -{},{old_length} +{new_start},{new_length} @@", old_start + 1)?;
    for Line { old, change } in lines {
        match change {
            Change::Keep => write_line(output, ' ', old)?,
            Change::Delete => write_line(output, '-', old)?,
            Change::Replace(new) => {
                write_line(output, '-', old)?;
                write_line(output, '+', new)?;
            }
        }
    }
    Ok(())
}

fn write_line(output: &mut impl Write, sign: char, line: &str) -> io::Result<()> {
    write!(output, "{sign}{line}")?;
    if line.ends_with('\n') { Ok(()) } else { writeln!(output, "\n\\ No newline at end of file") }
}
