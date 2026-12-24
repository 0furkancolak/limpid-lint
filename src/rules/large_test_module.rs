//! A long `#[cfg(test)] mod tests { ... }` hides the code around it.

use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Attribute, ItemMod, Meta, Token};

use super::Rule;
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

fn is_cfg_test(attribute: &Attribute) -> bool {
    attribute.path().is_ident("cfg")
        && attribute.parse_args::<Meta>().is_ok_and(|condition| requires_test(&condition))
}

/// True for `test` and `all(test, ...)`, false for `not(test)` and `any(test, ...)`.
fn requires_test(condition: &Meta) -> bool {
    match condition {
        Meta::Path(path) => path.is_ident("test"),
        Meta::List(list) if list.path.is_ident("all") => {
            let parts = list.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated);
            parts.is_ok_and(|parts| parts.iter().any(requires_test))
        }
        _ => false,
    }
}
