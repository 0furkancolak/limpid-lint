//! Reads one file from disk and parses it.

use std::fs::{self, File};
use std::io::Read;
use std::path::Path;

use proc_macro2::{Span, TokenStream};

use crate::nesting;

#[cfg(test)]
mod tests;

pub const MAX_FILE_BYTES: u64 = 1024 * 1024;

pub struct ParsedSource<'text> {
    /// The text that token positions refer to.
    pub text: &'text str,
    pub tokens: TokenStream,
    pub ast: syn::File,
}

pub fn read_limited(path: &Path) -> Result<String, String> {
    read_file(path, MAX_FILE_BYTES)
}

pub fn read_file(path: &Path, max_bytes: u64) -> Result<String, String> {
    // Opening a named pipe would block until somebody writes to it.
    let metadata = fs::metadata(path).map_err(|error| error.to_string())?;
    if !metadata.is_file() {
        return Err("not a regular file".to_owned());
    }

    read_text(File::open(path).map_err(|error| error.to_string())?, max_bytes)
}

pub fn read_text(input: impl Read, max_bytes: u64) -> Result<String, String> {
    let mut bytes = Vec::new();
    input.take(max_bytes + 1).read_to_end(&mut bytes).map_err(|error| error.to_string())?;
    if bytes.len() as u64 > max_bytes {
        return Err(format!("larger than {max_bytes} bytes"));
    }
    String::from_utf8(bytes).map_err(|_| "not valid UTF-8".to_owned())
}

pub fn parse(text: &str) -> Result<ParsedSource<'_>, String> {
    let text = without_shebang(text.trim_start_matches('\u{feff}'));
    let tokens: TokenStream =
        text.parse().map_err(|error: proc_macro2::LexError| describe(error.span(), &error.to_string()))?;
    if let Some(span) = nesting::find_too_deep(&tokens) {
        return Err(describe(span, "the code is nested too deeply"));
    }
    let ast = syn::parse2(tokens.clone()).map_err(|error| describe(error.span(), &error.to_string()))?;
    Ok(ParsedSource { text, tokens, ast })
}

/// Drops a `#!/usr/bin/env ...` line but keeps its line break, so line numbers stay right.
fn without_shebang(text: &str) -> &str {
    let is_attribute = text.strip_prefix("#!").is_some_and(|rest| rest.trim_start().starts_with('['));
    if !text.starts_with("#!") || is_attribute {
        return text;
    }
    text.find('\n').map_or("", |line_end| &text[line_end..])
}

fn describe(span: Span, problem: &str) -> String {
    format!("line {}: {problem}", span.start().line)
}
