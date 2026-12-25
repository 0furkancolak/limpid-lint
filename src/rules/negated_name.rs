//! `if !is_not_ready`: a negative name makes every negation a double one.

use syn::visit::{self, Visit};
use syn::{Field, FnArg, Ident, ImplItemFn, ItemConst, ItemImpl, ItemStatic, Local, Pat, PatType};
use syn::{ReturnType, Signature, Type};

use super::Rule;
use crate::finding::Finding;

#[cfg(test)]
mod tests;

const NEGATIVE_WORDS: [&str; 4] = ["not", "no", "cannot", "never"];

/// `is_not_ready` can only be a bool, even when its type is not written down.
const QUESTION_WORDS: [&str; 8] = ["is", "are", "was", "has", "have", "can", "should", "does"];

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
    fn visit_field(&mut self, node: &'ast Field) {
        if let Some(name) = &node.ident {
            self.check_typed(name, &node.ty);
        }
    }

    fn visit_item_const(&mut self, node: &'ast ItemConst) {
        self.check_typed(&node.ident, &node.ty);
        visit::visit_item_const(self, node);
    }

    fn visit_item_static(&mut self, node: &'ast ItemStatic) {
        self.check_typed(&node.ident, &node.ty);
        visit::visit_item_static(self, node);
    }

    fn visit_signature(&mut self, node: &'ast Signature) {
        if let ReturnType::Type(_, returned) = &node.output {
            self.check_typed(&node.ident, returned);
        }
        for argument in &node.inputs {
            if let FnArg::Typed(argument) = argument {
                self.check_pattern(argument);
            }
        }
    }

    /// The names in `impl Trait for Type` were chosen by the trait.
    fn visit_item_impl(&mut self, node: &'ast ItemImpl) {
        if node.trait_.is_none() {
            return visit::visit_item_impl(self, node);
        }
        for item in &node.items {
            if let syn::ImplItem::Fn(ImplItemFn { block, .. }) = item {
                self.visit_block(block);
            }
        }
    }

    fn visit_local(&mut self, node: &'ast Local) {
        match &node.pat {
            Pat::Type(typed) => self.check_pattern(typed),
            Pat::Ident(pattern) if is_question(&pattern.ident) => self.check_name(&pattern.ident),
            _ => {}
        }
        visit::visit_local(self, node);
    }
}

impl Visitor {
    fn check_pattern(&mut self, typed: &PatType) {
        if let Pat::Ident(pattern) = &*typed.pat {
            self.check_typed(&pattern.ident, &typed.ty);
        }
    }

    fn check_typed(&mut self, name: &Ident, declared: &Type) {
        if matches!(declared, Type::Path(path) if path.path.is_ident("bool")) {
            self.check_name(name);
        }
    }

    fn check_name(&mut self, name: &Ident) {
        let lowercase = name.to_string().to_lowercase();
        let negative_words = lowercase.split('_').filter(|word| NEGATIVE_WORDS.contains(word)).count();
        if negative_words > self.max {
            let message = format!("`!{name}` would be a double negation; name the positive case instead");
            self.findings.push(Finding::new(Rule::NegatedName, name.span(), message));
        }
    }
}

fn is_question(name: &Ident) -> bool {
    let name = name.to_string();
    name.split_once('_').is_some_and(|(first, _)| QUESTION_WORDS.contains(&first))
}
