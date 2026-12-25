//! Code in a comment is neither compiled nor tested, and git remembers it anyway.

use proc_macro2::TokenStream;
use syn::{Block, Expr, Stmt};

use super::Rule;
use crate::comments::{LineComment, Placement, line_comments};
use crate::finding::Finding;
use crate::nesting;
use crate::silence;
use crate::source::ParsedSource;

#[cfg(test)]
mod tests;

/// Comments with a code fence show an example on purpose.
const CODE_FENCE: &str = "```";

pub fn check(source: &ParsedSource<'_>, max: usize) -> Vec<Finding> {
    let mut findings = Vec::new();
    for block in comment_blocks(line_comments(source)) {
        let code = code_lines(&block);
        if let (Some(first), Some(last)) = (code.first(), code.last())
            && code.len() > max
        {
            let message =
                format!("{} lines of commented-out code; delete it, git keeps the old version", code.len());
            let rule = Rule::CommentedOutCode;
            findings.push(Finding { rule, start: first.start, end: last.end(), message });
        }
    }
    findings
}

/// Joins comments on neighbouring lines. A comment behind code stands for itself.
fn comment_blocks(comments: Vec<LineComment<'_>>) -> Vec<Vec<LineComment<'_>>> {
    let mut blocks: Vec<Vec<LineComment<'_>>> = Vec::new();
    for comment in comments {
        if silence::instruction_of(&comment).is_some() {
            continue;
        }
        match blocks.last_mut() {
            Some(block) if block.last().is_some_and(|previous| continues(previous, &comment)) => {
                block.push(comment);
            }
            _ => blocks.push(vec![comment]),
        }
    }
    blocks
}

fn continues(previous: &LineComment<'_>, next: &LineComment<'_>) -> bool {
    let are_on_own_lines = [previous, next].iter().all(|comment| comment.placement == Placement::OwnLine);
    are_on_own_lines && next.start.line == previous.start.line + 1
}

/// The whole block if it reads as code, otherwise the lines that do so on their own.
fn code_lines<'block, 'text>(block: &'block [LineComment<'text>]) -> Vec<&'block LineComment<'text>> {
    let lines: Vec<&str> = block.iter().map(LineComment::content).collect();
    if lines.iter().any(|line| line.contains(CODE_FENCE)) {
        return Vec::new();
    }
    if is_code(&lines.join("\n")) {
        return block.iter().collect();
    }
    block.iter().filter(|comment| is_code(comment.content())).collect()
}

/// Prose rarely parses as Rust, but single words do. So at least one statement has to do something.
fn is_code(text: &str) -> bool {
    let Ok(tokens) = text.parse::<TokenStream>() else {
        return false;
    };
    if nesting::find_too_deep(&tokens).is_some() {
        return false;
    }
    let statements = syn::parse::Parser::parse2(Block::parse_within, tokens);
    statements.is_ok_and(|statements| statements.iter().any(is_meaningful))
}

fn is_meaningful(statement: &Stmt) -> bool {
    match statement {
        Stmt::Local(_) | Stmt::Item(_) => true,
        Stmt::Macro(node) => node.semi_token.is_some(),
        Stmt::Expr(expression, Some(_)) => does_something(expression),
        Stmt::Expr(expression, None) => {
            matches!(expression, Expr::If(_) | Expr::Match(_) | Expr::ForLoop(_) | Expr::While(_))
        }
    }
}

fn does_something(expression: &Expr) -> bool {
    matches!(
        expression,
        Expr::Assign(_)
            | Expr::Await(_)
            | Expr::Binary(_)
            | Expr::Call(_)
            | Expr::MethodCall(_)
            | Expr::Return(_)
            | Expr::Try(_)
    )
}
