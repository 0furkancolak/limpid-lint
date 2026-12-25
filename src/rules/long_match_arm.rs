//! A `match` arm that needs scrolling hides the other arms.

use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Arm, Macro};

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
    fn visit_arm(&mut self, node: &'ast Arm) {
        let body = node.body.span();
        let lines = body.end().line - body.start().line + 1;
        if lines > self.max {
            let message = format!("this match arm takes {lines} lines; move its body to a function");
            self.findings.push(Finding::new(Rule::LongMatchArm, node.pat.span(), message));
        }
        visit::visit_arm(self, node);
    }

    fn visit_macro(&mut self, node: &'ast Macro) {
        macro_arguments::visit(self, node);
    }
}
