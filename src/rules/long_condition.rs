//! `a && b || c && d ...`: the reader has to evaluate every part to know what is being asked.

use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{BinOp, Expr, ExprBinary, Macro};

use super::{Rule, macro_arguments};
use crate::finding::Finding;

#[cfg(test)]
mod tests;

pub fn check(file: &syn::File, max: usize) -> Vec<Finding> {
    let mut visitor = Visitor { max, findings: Vec::new() };
    visitor.visit_file(file);
    visitor.findings
}

struct Visitor {
    max: usize,
    findings: Vec<Finding>,
}

impl<'ast> Visit<'ast> for Visitor {
    /// Only the outermost `&&` or `||` gets here, because its parts are walked as a whole below.
    fn visit_expr_binary(&mut self, node: &'ast ExprBinary) {
        if !is_logical(&node.op) {
            return visit::visit_expr_binary(self, node);
        }
        let parts = condition_parts(node);
        let operators = parts.len() - 1;
        if operators > self.max {
            let message = format!("{operators} `&&`/`||` in one condition; give parts of it a name");
            self.findings.push(Finding::new(Rule::LongCondition, node.span(), message));
        }
        for part in parts {
            self.visit_expr(part);
        }
    }

    fn visit_macro(&mut self, node: &'ast Macro) {
        macro_arguments::visit(self, node);
    }
}

fn is_logical(operator: &BinOp) -> bool {
    matches!(operator, BinOp::And(_) | BinOp::Or(_))
}

/// Everything between the operators of `a && (b || !(c && d))`: a, b, c and d.
fn condition_parts(condition: &ExprBinary) -> Vec<&Expr> {
    let mut parts = Vec::new();
    let mut pending = vec![&*condition.left, &*condition.right];
    while let Some(expression) = pending.pop() {
        match expression {
            Expr::Binary(node) if is_logical(&node.op) => pending.extend([&*node.left, &*node.right]),
            Expr::Paren(node) => pending.push(&node.expr),
            Expr::Unary(node) if matches!(node.op, syn::UnOp::Not(_)) => pending.push(&node.expr),
            _ => parts.push(expression),
        }
    }
    parts
}
