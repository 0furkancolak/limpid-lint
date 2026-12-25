//! `// limpid-lint: allow(rule-name)` comments.
//!
//! A comment on its own line covers the item, statement or expression that starts right after it.
//! A comment behind code covers that line only.

use std::collections::{BTreeSet, HashMap};
use std::ops::RangeInclusive;

use proc_macro2::LineColumn;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Arm, Expr, FieldValue, ImplItem, Item, Macro, Stmt, TraitItem};

use crate::comments::{LineComment, Placement, line_comments};
use crate::finding::Finding;
use crate::rules::{Rule, macro_arguments};
use crate::source::ParsedSource;

#[cfg(test)]
mod tests;

const MARKER: &str = "limpid-lint:";

/// The rules named in one comment and the lines they are silenced on.
struct Silence<'text> {
    rules: Vec<Rule>,
    lines: RangeInclusive<usize>,
    /// Where the comment itself stands.
    start: LineColumn,
    end: LineColumn,
    comment: &'text str,
}

impl Silence<'_> {
    fn covers(&self, finding: &Finding) -> bool {
        self.rules.contains(&finding.rule) && self.lines.contains(&finding.start.line)
    }
}

pub struct Silences<'text>(Vec<Silence<'text>>);

/// A comment with names that silence nothing.
pub struct UselessAllow<'text> {
    pub finding: Finding,
    pub comment: &'text str,
    /// The names that are needed.
    pub kept: Vec<Rule>,
}

impl<'text> Silences<'text> {
    pub fn collect(source: &ParsedSource<'text>) -> Result<Self, String> {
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
            silences.push(Silence {
                rules,
                lines,
                start: comment.start,
                end: comment.end,
                comment: comment.text,
            });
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
    ) -> Vec<UselessAllow<'text>> {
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
            let is_unused = |rule: &Rule| has_run(*rule) && !used.contains(rule);
            let (unused, kept): (Vec<Rule>, Vec<Rule>) = silence.rules.iter().copied().partition(is_unused);
            if unused.len() > max {
                useless.push(UselessAllow::new(silence, &unused, kept));
            }
        }
        useless
    }
}

impl<'text> UselessAllow<'text> {
    fn new(silence: &Silence<'text>, unused: &[Rule], kept: Vec<Rule>) -> Self {
        let names = unused.iter().map(|rule| rule.name()).collect::<Vec<_>>().join(", ");
        let finding = Finding {
            rule: Rule::UnusedAllow,
            start: silence.start,
            end: silence.end,
            message: format!("nothing to silence here for {names}; remove it"),
        };
        Self { finding, comment: silence.comment, kept }
    }
}

struct MarkedComment<'text> {
    start: LineColumn,
    end: LineColumn,
    text: &'text str,
    /// What follows the marker.
    instruction: &'text str,
    /// Where the covered code starts, or `None` for a comment behind code.
    next_code: Option<LineColumn>,
}

fn marked_comments<'text>(source: &ParsedSource<'text>) -> Vec<MarkedComment<'text>> {
    let mut marked = Vec::new();
    for comment in line_comments(source) {
        if let Some(instruction) = instruction_of(&comment) {
            let next_code = comment.next_code.filter(|_| comment.placement == Placement::OwnLine);
            marked.push(MarkedComment {
                start: comment.start,
                end: comment.end(),
                text: comment.text,
                instruction,
                next_code,
            });
        }
    }
    marked
}

/// What follows the marker, if the comment has one.
pub fn instruction_of<'text>(comment: &LineComment<'text>) -> Option<&'text str> {
    comment.content().trim_start().strip_prefix(MARKER)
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
