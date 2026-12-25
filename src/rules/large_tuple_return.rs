//! `-> (u32, String, u32, bool)`: the caller cannot tell which value is which.

use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{ImplItem, ItemImpl, ReturnType, Signature, TypeFnPtr, TypeParamBound, TypeTuple};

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
    fn visit_signature(&mut self, node: &'ast Signature) {
        let ReturnType::Type(_, returned) = &node.output else {
            return;
        };
        let mut finder = LargestTuple(None);
        finder.visit_type(returned);
        if let LargestTuple(Some(tuple)) = finder
            && tuple.elems.len() > self.max
        {
            let message = format!(
                "`{}` returns {} values without names; return a struct instead",
                node.ident,
                tuple.elems.len()
            );
            self.findings.push(Finding::new(Rule::LargeTupleReturn, tuple.span(), message));
        }
    }

    /// The return types in `impl Trait for Type` were chosen by the trait.
    fn visit_item_impl(&mut self, node: &'ast ItemImpl) {
        if node.trait_.is_none() {
            return visit::visit_item_impl(self, node);
        }
        for item in &node.items {
            if let ImplItem::Fn(function) = item {
                self.visit_block(&function.block);
            }
        }
    }
}

/// Also looks inside `Result<(A, B, C, D), Error>`, but not into function types.
struct LargestTuple<'ast>(Option<&'ast TypeTuple>);

impl<'ast> Visit<'ast> for LargestTuple<'ast> {
    fn visit_type_tuple(&mut self, node: &'ast TypeTuple) {
        let Self(largest) = self;
        if largest.is_none_or(|largest| node.elems.len() > largest.elems.len()) {
            *largest = Some(node);
        }
        visit::visit_type_tuple(self, node);
    }

    fn visit_type_fn_ptr(&mut self, _: &'ast TypeFnPtr) {}

    fn visit_type_param_bound(&mut self, _: &'ast TypeParamBound) {}
}
