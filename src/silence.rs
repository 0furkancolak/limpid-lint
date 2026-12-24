//! `// limpid-lint: allow(rule-name)` comments.
//!
//! A comment on its own line covers the item, statement or expression that starts right after it.
//! A comment behind code covers that line only.

use std::collections::{BTreeSet, HashMap};
use std::ops::RangeInclusive;

use proc_macro2::{LineColumn, Span, TokenStream, TokenTree};
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Arm, Expr, FieldValue, ImplItem, Item, Macro, Stmt, TraitItem};

use crate::finding::Finding;
use crate::rules::{Rule, macro_arguments};
use crate::source::ParsedSource;

#[cfg(test)]
mod tests;

const MARKER: &str = "limpid-lint:";
const FILE_START: LineColumn = LineColumn { line: 1, column: 0 };

/// The rules named in one comment and the lines they are silenced on.
struct Silence {
    rules: Vec<Rule>,
    lines: RangeInclusive<usize>,
    /// Where the comment itself stands.
    comment: LineColumn,
}

impl Silence {
    fn covers(&self, finding: &Finding) -> bool {
        self.rules.contains(&finding.rule) && self.lines.contains(&finding.start.line)
    }
}

pub struct Silences(Vec<Silence>);

impl Silences {
    pub fn collect(source: &ParsedSource<'_>) -> Result<Self, String> {
        let comments = marked_comments(source);
        let covered_nodes =
            NodeEnds::find(&source.ast, comments.iter().filter_map(|comment| comment.next_code));

        let mut silences = Vec::new();
        for comment in comments {
            let rules = parse_rules(comment.instruction)
                .map_err(|problem| format!("line {}: {problem}", comment.start.line))?;
            let lines = match comment.next_code {
                Some(start) => start.line..=covered_nodes.last_line(start),
                None => comment.start.line..=comment.start.line,
            };
            silences.push(Silence { rules, lines, comment: comment.start });
        }
        Ok(Self(silences))
    }

    pub fn covers(&self, finding: &Finding) -> bool {
        let Self(silences) = self;
        silences.iter().any(|silence| silence.covers(finding))
    }

    /// Comments that name more than `max` rules without silencing any of the `findings`.
    /// Rules that did not run cannot be judged. A comment can allow itself to have no effect,
    /// for example because the problem only exists on some platforms.
    pub fn without_effect(
        &self,
        findings: &[Finding],
        has_run: impl Fn(Rule) -> bool,
        max: usize,
    ) -> Vec<Finding> {
        let Self(silences) = self;
        let mut useless = Vec::new();
        for silence in silences {
            if silence.rules.contains(&Rule::UnusedAllow) {
                continue;
            }
            let used: BTreeSet<Rule> = findings
                .iter()
                .filter(|finding| silence.covers(finding))
                .map(|finding| finding.rule)
                .collect();
            let is_unused = |rule: &&Rule| has_run(**rule) && !used.contains(rule);
            let names: Vec<&str> = silence.rules.iter().filter(is_unused).map(|rule| rule.name()).collect();
            if names.len() > max {
                let message = format!("nothing to silence here for {}; remove it", names.join(", "));
                useless.push(Finding { rule: Rule::UnusedAllow, start: silence.comment, message });
            }
        }
        useless
    }
}

struct MarkedComment<'text> {
    start: LineColumn,
    /// What follows the marker.
    instruction: &'text str,
    /// Where the covered code starts, or `None` for a comment behind code.
    next_code: Option<LineColumn>,
}

/// Comments are not tokens, so they are whatever lies between two neighbouring tokens.
/// Searching only there keeps string literals from being mistaken for comments.
fn marked_comments<'text>(source: &ParsedSource<'text>) -> Vec<MarkedComment<'text>> {
    let mut comments = Vec::new();
    let mut code_end = CodeEnd { offset: 0, position: FILE_START, has_code: false };

    for span in token_spans(&source.tokens) {
        let range = span.byte_range();
        let gap = source.text.get(code_end.offset..range.start).unwrap_or_default();
        comments.extend(marked_comments_in_gap(gap, &code_end, Some(span.start())));
        if range.end > code_end.offset {
            code_end = CodeEnd { offset: range.end, position: span.end(), has_code: true };
        }
    }

    let rest = source.text.get(code_end.offset..).unwrap_or_default();
    comments.extend(marked_comments_in_gap(rest, &code_end, None));
    comments
}

/// Where the last token before a gap ends.
struct CodeEnd {
    offset: usize,
    position: LineColumn,
    /// False before the first token of the file.
    has_code: bool,
}

fn marked_comments_in_gap<'text>(
    gap: &'text str,
    code_end: &CodeEnd,
    next_code: Option<LineColumn>,
) -> Vec<MarkedComment<'text>> {
    let mut comments = Vec::new();
    for comment in line_comments(gap) {
        let Some(instruction) = comment.text.trim_start().strip_prefix(MARKER) else {
            continue;
        };
        let is_behind_code = code_end.has_code && comment.line_in_gap == 0;
        comments.push(MarkedComment {
            start: comment.start(code_end),
            instruction,
            next_code: next_code.filter(|_| !is_behind_code),
        });
    }
    comments
}

struct LineComment<'text> {
    /// Counted from zero.
    line_in_gap: usize,
    /// Characters between the line break, or the start of the gap, and the comment.
    column_in_gap: usize,
    /// Without the leading `//`.
    text: &'text str,
}

impl LineComment<'_> {
    fn start(&self, code_end: &CodeEnd) -> LineColumn {
        let line = code_end.position.line + self.line_in_gap;
        let is_on_code_line = self.line_in_gap == 0;
        let column_before_gap = if is_on_code_line { code_end.position.column } else { 0 };
        LineColumn { line, column: column_before_gap + self.column_in_gap }
    }
}

/// The `//` comments between two tokens. Whatever stands inside `/* ... */` is skipped.
fn line_comments(gap: &str) -> Vec<LineComment<'_>> {
    let mut comments = Vec::new();
    let mut line_in_gap = 0;
    let mut rest = gap;
    while let Some(start) = rest.find('/') {
        let (space, comment) = rest.split_at(start);
        line_in_gap += count_line_breaks(space);

        let length = if comment.starts_with("/*") {
            block_comment_length(comment)
        } else {
            let line = comment.lines().next().unwrap_or_default();
            let column_in_gap = characters_in_last_line(&gap[..gap.len() - comment.len()]);
            comments.push(LineComment { line_in_gap, column_in_gap, text: line.trim_start_matches('/') });
            line.len()
        };
        let (skipped, remaining) = comment.split_at(length);
        line_in_gap += count_line_breaks(skipped);
        rest = remaining;
    }
    comments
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

fn characters_in_last_line(text: &str) -> usize {
    text.chars().rev().take_while(|character| *character != '\n').count()
}

fn count_line_breaks(text: &str) -> usize {
    text.matches('\n').count()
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

/// Reads `allow(rule-a, rule-b)`; text behind the bracket is free for a reason.
fn parse_rules(instruction: &str) -> Result<Vec<Rule>, String> {
    let names = instruction
        .trim_start()
        .strip_prefix("allow(")
        .and_then(|rest| rest.split_once(')'))
        .map(|(names, _reason)| names)
        .ok_or_else(|| format!("expected `{MARKER} allow(rule-name)`"))?;
    names.split(',').map(|name| parse_rule(name.trim())).collect()
}

fn parse_rule(name: &str) -> Result<Rule, String> {
    Rule::from_name(name).ok_or_else(|| format!("unknown rule `{name}` in a silencing comment"))
}

/// For each wanted position, the last line of the largest syntax node starting there.
/// All positions are looked up in one walk, so many comments do not mean many walks.
struct NodeEnds(HashMap<LineColumn, usize>);

impl NodeEnds {
    fn find(file: &syn::File, starts: impl Iterator<Item = LineColumn>) -> Self {
        let mut ends = Self(starts.map(|start| (start, start.line)).collect());
        if !ends.0.is_empty() {
            ends.visit_file(file);
        }
        ends
    }

    /// Without a node at `start`, only that line is covered.
    fn last_line(&self, start: LineColumn) -> usize {
        self.0.get(&start).copied().unwrap_or(start.line)
    }

    fn consider(&mut self, node: &impl Spanned) {
        let span = node.span();
        if let Some(last_line) = self.0.get_mut(&span.start()) {
            *last_line = span.end().line.max(*last_line);
        }
    }
}

impl<'ast> Visit<'ast> for NodeEnds {
    fn visit_item(&mut self, node: &'ast Item) {
        self.consider(node);
        visit::visit_item(self, node);
    }

    fn visit_impl_item(&mut self, node: &'ast ImplItem) {
        self.consider(node);
        visit::visit_impl_item(self, node);
    }

    fn visit_trait_item(&mut self, node: &'ast TraitItem) {
        self.consider(node);
        visit::visit_trait_item(self, node);
    }

    fn visit_stmt(&mut self, node: &'ast Stmt) {
        self.consider(node);
        visit::visit_stmt(self, node);
    }

    fn visit_arm(&mut self, node: &'ast Arm) {
        self.consider(node);
        visit::visit_arm(self, node);
    }

    fn visit_field_value(&mut self, node: &'ast FieldValue) {
        self.consider(node);
        visit::visit_field_value(self, node);
    }

    fn visit_expr(&mut self, node: &'ast Expr) {
        self.consider(node);
        visit::visit_expr(self, node);
    }

    fn visit_macro(&mut self, node: &'ast Macro) {
        macro_arguments::visit(self, node);
    }
}
