//! `row.2` and `fields[4]`: the number does not say what is stored there.

use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Expr, ExprField, ExprIndex, ExprLit, ExprRange, Lit, Macro, Member};

use super::{Rule, macro_arguments};
use crate::finding::Finding;

#[cfg(test)]
mod tests;

pub fn check(file: &syn::File, max: usize) -> Vec<Finding> {
    let mut visitor = Visitor { max: max as u128, findings: Vec::new() };
    visitor.visit_file(file);
    visitor.findings
}

struct Visitor {
    max: u128,
    findings: Vec<Finding>,
}

impl<'ast> Visit<'ast> for Visitor {
    fn visit_expr_field(&mut self, node: &'ast ExprField) {
        if let Member::Unnamed(field) = &node.member
            && u128::from(field.index) > self.max
        {
            let message =
                format!("tuple field `.{}` has no name; destructure it or use a struct", field.index);
            self.findings.push(Finding::new(Rule::MagicIndex, field.span, message));
        }
        visit::visit_expr_field(self, node);
    }

    fn visit_expr_index(&mut self, node: &'ast ExprIndex) {
        if let Some(number) = largest_literal(&node.index).filter(|number| *number > self.max) {
            let message =
                format!("index {number} is unexplained; use a named constant, a pattern or a struct");
            self.findings.push(Finding::new(Rule::MagicIndex, node.index.span(), message));
        }
        visit::visit_expr_index(self, node);
    }

    fn visit_macro(&mut self, node: &'ast Macro) {
        macro_arguments::visit(self, node);
    }
}

/// The literal in `[3]`, `[(3)]` or `[3 as usize]`, or the larger one in a range such as `[4..8]`.
fn largest_literal(index: &Expr) -> Option<u128> {
    match index {
        Expr::Lit(ExprLit { lit: Lit::Int(number), .. }) => number.base10_parse().ok(),
        Expr::Range(ExprRange { start, end, .. }) => {
            let bounds = [start, end].into_iter().flatten();
            bounds.filter_map(|bound| largest_literal(bound)).max()
        }
        Expr::Paren(node) => largest_literal(&node.expr),
        Expr::Cast(node) => largest_literal(&node.expr),
        _ => None,
    }
}
