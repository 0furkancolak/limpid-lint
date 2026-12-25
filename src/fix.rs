//! Removes silencing comments that have no effect. Nothing else is changed automatically: every
//! other finding needs a name or a decision from a person.

use crate::silence::UselessAllow;
use crate::source::{self, ParsedSource};

#[cfg(test)]
mod tests;

/// One line of the old text, with its line break, and what becomes of it.
#[derive(Debug, PartialEq)]
pub struct Line<'text> {
    pub old: &'text str,
    pub change: Change,
}

#[derive(Debug, PartialEq)]
pub enum Change {
    Keep,
    Delete,
    Replace(String),
}

/// `None` when there is nothing to fix.
pub fn fix<'text>(
    text: &'text str,
    parsed: &ParsedSource<'_>,
    useless: &[UselessAllow<'_>],
) -> Result<Option<Vec<Line<'text>>>, String> {
    let mut lines: Vec<Line> =
        text.split_inclusive('\n').map(|old| Line { old, change: Change::Keep }).collect();
    for allow in useless {
        if let Some(line) = lines.get_mut(allow.finding.start.line.saturating_sub(1)) {
            line.change = without_useless_names(line.old, allow);
        }
    }
    if lines.iter().all(|line| line.change == Change::Keep) {
        return Ok(None);
    }

    let has_same_code = source::parse(&new_text(&lines))
        .is_ok_and(|fixed| fixed.tokens.to_string() == parsed.tokens.to_string());
    if !has_same_code {
        return Err("not fixed, because the code would change".to_owned());
    }
    Ok(Some(lines))
}

pub fn new_text(lines: &[Line<'_>]) -> String {
    let parts = lines.iter().map(|line| match &line.change {
        Change::Keep => line.old,
        Change::Delete => "",
        Change::Replace(new) => new,
    });
    parts.collect()
}

fn without_useless_names(line: &str, allow: &UselessAllow<'_>) -> Change {
    let content = line.trim_end_matches(['\r', '\n']);
    let (_, line_break) = line.split_at(content.len());
    // A `//` comment always reaches to the end of its line.
    let Some(before) = content.strip_suffix(allow.comment) else {
        return Change::Keep;
    };
    if !allow.kept.is_empty() {
        return match with_names(allow) {
            Some(comment) => Change::Replace(format!("{before}{comment}{line_break}")),
            None => Change::Keep,
        };
    }
    match before.trim_end() {
        "" => Change::Delete,
        code => Change::Replace(format!("{code}{line_break}")),
    }
}

/// The comment with a shorter list; the reason behind the list stays.
fn with_names(allow: &UselessAllow<'_>) -> Option<String> {
    let (start, rest) = allow.comment.split_once('(')?;
    let (_, reason) = rest.split_once(')')?;
    let names = allow.kept.iter().map(|rule| rule.name()).collect::<Vec<_>>().join(", ");
    Some(format!("{start}({names}){reason}"))
}
