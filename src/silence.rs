//! `// readable-rust: allow(rule-name)` comments.
//!
//! A comment on its own line covers the item, statement or expression that starts right after it.
//! A comment behind code covers that line only.

use std::collections::HashMap;
use std::ops::RangeInclusive;

use proc_macro2::{LineColumn, Span, TokenStream, TokenTree};
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Arm, Expr, FieldValue, ImplItem, Item, Stmt, TraitItem};

use crate::finding::Finding;
use crate::rules::Rule;
use crate::source::ParsedSource;

#[cfg(test)]
mod tests;

const MARKER: &str = "readable-rust:";

/// The rules named in one comment and the lines they are silenced on.
struct Silence {
    rules: Vec<Rule>,
    lines: RangeInclusive<usize>,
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
                .map_err(|problem| format!("line {}: {problem}", comment.line))?;
            let lines = match comment.next_code {
                Some(start) => start.line..=covered_nodes.last_line(start),
                None => comment.line..=comment.line,
            };
            silences.push(Silence { rules, lines });
        }
        Ok(Self(silences))
    }

    pub fn covers(&self, finding: &Finding) -> bool {
        let Self(silences) = self;
        silences.iter().any(|silence| {
            silence.rules.contains(&finding.rule) && silence.lines.contains(&finding.start.line)
        })
    }
}

struct MarkedComment<'text> {
    line: usize,
    /// What follows the marker.
    instruction: &'text str,
    /// Where the covered code starts, or `None` for a comment behind code.
    next_code: Option<LineColumn>,
}

/// Comments are not tokens, so they are whatever lies between two neighbouring tokens.
/// Searching only there keeps string literals from being mistaken for comments.
fn marked_comments<'text>(source: &ParsedSource<'text>) -> Vec<MarkedComment<'text>> {
    let mut comments = Vec::new();
    let mut code_end = 0;
    let mut code_end_line = 0;

    for span in token_spans(&source.tokens) {
        let range = span.byte_range();
        let gap = source.text.get(code_end..range.start).unwrap_or_default();
        let first_line = code_end_line.max(1);
        for (line, text) in (first_line..).zip(gap.lines()) {
            let next_code = (line != code_end_line).then(|| span.start());
            comments.extend(marked_comment(line, text, next_code));
        }
        if range.end > code_end {
            code_end = range.end;
            code_end_line = span.end().line;
        }
    }

    // Behind the last token there is no code left to cover, except on that token's own line.
    let last_line = source.text.get(code_end..).and_then(|rest| rest.lines().next());
    comments.extend(last_line.and_then(|text| marked_comment(code_end_line, text, None)));
    comments
}

fn marked_comment(line: usize, text: &str, next_code: Option<LineColumn>) -> Option<MarkedComment<'_>> {
    let comment = text.trim_start().strip_prefix("//")?;
    let instruction = comment.trim_start().strip_prefix(MARKER)?;
    Some(MarkedComment { line, instruction, next_code })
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
}
