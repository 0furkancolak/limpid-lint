//! Reads one file from disk and parses it.

use std::fs::{self, File};
use std::io::Read;
use std::path::Path;

use proc_macro2::{Delimiter, Span, TokenStream, TokenTree, token_stream};

#[cfg(test)]
mod tests;

const MAX_FILE_BYTES: u64 = 1024 * 1024;

/// `syn` parses recursively, so unbounded nesting would overflow the stack and kill the process.
const MAX_OPEN_BRACKETS: usize = 256;

/// Nesting also happens without brackets: `!!!!x` or `a = b = c`. Its depth is at most the number
/// of tokens since the expression began, summed over all open brackets.
const MAX_EXPRESSION_TOKENS: usize = 5_000;

pub struct ParsedSource<'text> {
    /// The text that token positions refer to.
    pub text: &'text str,
    pub tokens: TokenStream,
    pub ast: syn::File,
}

pub fn read_limited(path: &Path) -> Result<String, String> {
    // Opening a named pipe would block until somebody writes to it.
    let metadata = fs::metadata(path).map_err(|error| error.to_string())?;
    if !metadata.is_file() {
        return Err("not a regular file".to_owned());
    }

    let file = File::open(path).map_err(|error| error.to_string())?;
    let mut bytes = Vec::new();
    file.take(MAX_FILE_BYTES + 1).read_to_end(&mut bytes).map_err(|error| error.to_string())?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(format!("larger than {MAX_FILE_BYTES} bytes"));
    }
    String::from_utf8(bytes).map_err(|_| "not valid UTF-8".to_owned())
}

pub fn parse(text: &str) -> Result<ParsedSource<'_>, String> {
    let text = without_shebang(text.trim_start_matches('\u{feff}'));
    let tokens: TokenStream =
        text.parse().map_err(|error: proc_macro2::LexError| describe(error.span(), &error.to_string()))?;
    reject_deep_nesting(&tokens)?;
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

/// One bracket that is still open while its content is read.
struct OpenBracket {
    tokens: token_stream::IntoIter,
    expression_tokens: usize,
    is_after_block: bool,
}

impl OpenBracket {
    fn new(tokens: TokenStream) -> Self {
        Self { tokens: tokens.into_iter(), expression_tokens: 0, is_after_block: false }
    }

    /// Whether `token` cannot belong to the expression before it.
    fn is_boundary(&self, token: &TokenTree) -> bool {
        match token {
            TokenTree::Punct(mark) if self.is_after_block => matches!(mark.as_char(), ',' | ';' | '#'),
            TokenTree::Punct(mark) => matches!(mark.as_char(), ',' | ';'),
            // `{}` ends a statement or item unless the next word continues it.
            TokenTree::Ident(word) => self.is_after_block && word != "else" && word != "as",
            _ => false,
        }
    }
}

fn reject_deep_nesting(tokens: &TokenStream) -> Result<(), String> {
    let mut open_brackets = vec![OpenBracket::new(tokens.clone())];
    let mut expression_tokens = 0;

    while let Some(innermost) = open_brackets.last_mut() {
        let Some(token) = innermost.tokens.next() else {
            expression_tokens -= innermost.expression_tokens;
            open_brackets.pop();
            continue;
        };
        if innermost.is_boundary(&token) {
            expression_tokens -= innermost.expression_tokens;
            innermost.expression_tokens = 0;
        } else {
            expression_tokens += 1;
            innermost.expression_tokens += 1;
        }
        innermost.is_after_block = is_block(&token);
        if expression_tokens > MAX_EXPRESSION_TOKENS || open_brackets.len() > MAX_OPEN_BRACKETS {
            return Err(describe(token.span(), "the code is nested too deeply"));
        }
        if let TokenTree::Group(group) = token {
            open_brackets.push(OpenBracket::new(group.stream()));
        }
    }
    Ok(())
}

fn is_block(token: &TokenTree) -> bool {
    matches!(token, TokenTree::Group(group) if group.delimiter() == Delimiter::Brace)
}

fn describe(span: Span, problem: &str) -> String {
    format!("line {}: {problem}", span.start().line)
}
