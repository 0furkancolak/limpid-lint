//! A long `#[cfg(test)] mod tests { ... }` hides the code around it.

use syn::ItemMod;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};

use super::Rule;
use crate::finding::Finding;
use crate::test_code::is_cfg_test;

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
    fn visit_item_mod(&mut self, node: &'ast ItemMod) {
        match inline_line_count(node) {
            Some(lines) if lines > self.max && node.attrs.iter().any(is_cfg_test) => {
                let message =
                    format!("test module `{}` takes {lines} lines here; move it to its own file", node.ident);
                self.findings.push(Finding::new(Rule::LargeTestModule, node.mod_token.span(), message));
            }
            _ => visit::visit_item_mod(self, node),
        }
    }
}

/// Lines from `mod` to the closing brace, or `None` for `mod tests;`.
fn inline_line_count(node: &ItemMod) -> Option<usize> {
    let (brace, _) = node.content.as_ref()?;
    let first_line = node.mod_token.span().start().line;
    let last_line = brace.span.close().end().line;
    Some(last_line - first_line + 1)
}
