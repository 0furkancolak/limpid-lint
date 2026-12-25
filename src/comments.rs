//! Finds `//` comments. They are not tokens, so they are whatever lies between two neighbouring
//! tokens. Searching only there keeps string literals from being mistaken for comments.
//! Doc comments are tokens and are therefore not found here.

use proc_macro2::{LineColumn, Span, TokenStream, TokenTree};

use crate::source::ParsedSource;

#[cfg(test)]
mod tests;

const FILE_START: LineColumn = LineColumn { line: 1, column: 0 };

pub struct LineComment<'text> {
    pub start: LineColumn,
    /// Byte position of the slashes in the source text.
    pub offset: usize,
    /// The whole comment with its slashes, without the line break.
    pub text: &'text str,
    pub placement: Placement,
    /// Where the next token starts, if there is one.
    pub next_code: Option<LineColumn>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Placement {
    BehindCode,
    OwnLine,
}

impl<'text> LineComment<'text> {
    pub fn end(&self) -> LineColumn {
        advance(self.start, self.text)
    }

    pub fn content(&self) -> &'text str {
        self.text.trim_start_matches('/')
    }
}

pub fn line_comments<'text>(source: &ParsedSource<'text>) -> Vec<LineComment<'text>> {
    let mut comments = Vec::new();
    let mut gap = Gap { offset: 0, position: FILE_START, first_line: Placement::OwnLine };

    for span in token_spans(&source.tokens) {
        let range = span.byte_range();
        let text = source.text.get(gap.offset..range.start).unwrap_or_default();
        gap.collect_comments(text, Some(span.start()), &mut comments);
        if range.end > gap.offset {
            gap = Gap { offset: range.end, position: span.end(), first_line: Placement::BehindCode };
        }
    }

    let rest = source.text.get(gap.offset..).unwrap_or_default();
    gap.collect_comments(rest, None, &mut comments);
    comments
}

/// The place between two tokens, or before the first one.
struct Gap {
    offset: usize,
    position: LineColumn,
    /// Where a comment on the first line of the gap stands.
    first_line: Placement,
}

impl Gap {
    /// Whatever stands inside `/* ... */` is skipped.
    fn collect_comments<'text>(
        &self,
        text: &'text str,
        next_code: Option<LineColumn>,
        comments: &mut Vec<LineComment<'text>>,
    ) {
        let mut position = self.position;
        let mut rest = text;
        while let Some(start) = rest.find('/') {
            let (space, comment) = rest.split_at(start);
            position = advance(position, space);

            let length = if comment.starts_with("/*") {
                block_comment_length(comment)
            } else {
                let line = comment.lines().next().unwrap_or_default();
                let is_on_first_line = position.line == self.position.line;
                comments.push(LineComment {
                    start: position,
                    offset: self.offset + text.len() - comment.len(),
                    text: line,
                    placement: if is_on_first_line { self.first_line } else { Placement::OwnLine },
                    next_code,
                });
                line.len()
            };
            let (skipped, remaining) = comment.split_at(length);
            position = advance(position, skipped);
            rest = remaining;
        }
    }
}

/// The position behind `text` when it starts at `position`.
fn advance(position: LineColumn, text: &str) -> LineColumn {
    let line = position.line + text.matches('\n').count();
    match text.rsplit_once('\n') {
        Some((_, last_line)) => LineColumn { line, column: last_line.chars().count() },
        None => LineColumn { line, column: position.column + text.chars().count() },
    }
}

/// Block comments can contain other block comments.
fn block_comment_length(text: &str) -> usize {
    const DELIMITER_LENGTH: usize = "/*".len();
    let mut open_comments = 0;
    let mut position = 0;
    while let Some(rest) = text.get(position..).filter(|rest| !rest.is_empty()) {
        if rest.starts_with("/*") {
            open_comments += 1;
            position += DELIMITER_LENGTH;
        } else if rest.starts_with("*/") {
            open_comments -= 1;
            position += DELIMITER_LENGTH;
        } else {
            position += rest.chars().next().map_or(0, char::len_utf8);
        }
        if open_comments == 0 {
            return position;
        }
    }
    text.len()
}

/// Spans in source order; a bracketed group contributes its two brackets.
fn token_spans(tokens: &TokenStream) -> Vec<Span> {
    let mut spans = Vec::new();
    collect_token_spans(tokens.clone(), &mut spans);
    spans
}

fn collect_token_spans(tokens: TokenStream, spans: &mut Vec<Span>) {
    for token in tokens {
        match token {
            TokenTree::Group(group) => {
                spans.push(group.span_open());
                collect_token_spans(group.stream(), spans);
                spans.push(group.span_close());
            }
            other => spans.push(other.span()),
        }
    }
}
