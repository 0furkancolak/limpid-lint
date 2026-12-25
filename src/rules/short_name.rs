//! A one-letter name is fine for a few lines, but not when its meaning has to be remembered.

use std::collections::HashMap;

use proc_macro2::{TokenStream, TokenTree};
use quote::ToTokens;
use syn::visit::{self, Visit};
use syn::{Arm, Block, Expr, ExprClosure, ExprForLoop, ExprIf, ExprWhile, FnArg, Ident, ImplItemFn};
use syn::{ItemFn, Pat, PatIdent, Signature, Stmt};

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
    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        self.check_names(argument_patterns(&node.sig), &node.block);
        visit::visit_item_fn(self, node);
    }

    fn visit_impl_item_fn(&mut self, node: &'ast ImplItemFn) {
        self.check_names(argument_patterns(&node.sig), &node.block);
        visit::visit_impl_item_fn(self, node);
    }

    fn visit_expr_closure(&mut self, node: &'ast ExprClosure) {
        self.check_names(node.inputs.iter(), &node.body);
        visit::visit_expr_closure(self, node);
    }

    fn visit_block(&mut self, node: &'ast Block) {
        let locals = node.stmts.iter().filter_map(|statement| match statement {
            Stmt::Local(local) => Some(&local.pat),
            _ => None,
        });
        self.check_names(locals, node);
        visit::visit_block(self, node);
    }

    fn visit_expr_for_loop(&mut self, node: &'ast ExprForLoop) {
        self.check_names([&*node.pat], &node.body);
        visit::visit_expr_for_loop(self, node);
    }

    fn visit_expr_if(&mut self, node: &'ast ExprIf) {
        self.check_names(condition_patterns(&node.cond), &node.then_branch);
        visit::visit_expr_if(self, node);
    }

    fn visit_expr_while(&mut self, node: &'ast ExprWhile) {
        self.check_names(condition_patterns(&node.cond), &node.body);
        visit::visit_expr_while(self, node);
    }

    fn visit_arm(&mut self, node: &'ast Arm) {
        self.check_names([&node.pat], &node.body);
        visit::visit_arm(self, node);
    }
}

impl Visitor {
    /// Checks the names that `patterns` introduce for the code in `scope`.
    fn check_names<'ast>(&mut self, patterns: impl IntoIterator<Item = &'ast Pat>, scope: &impl ToTokens) {
        let mut names = OneLetterNames(Vec::new());
        for pattern in patterns {
            names.visit_pat(pattern);
        }
        let OneLetterNames(names) = names;
        if names.is_empty() {
            return;
        }

        let mut last_uses = HashMap::new();
        collect_last_uses(scope.to_token_stream(), &mut last_uses);
        for name in names {
            let first_line = name.span().start().line;
            let last_line = last_uses.get(&name.to_string()).copied().unwrap_or(first_line);
            let lines = last_line.saturating_sub(first_line) + 1;
            if lines > self.max {
                let message = format!("`{name}` is still used {lines} lines later; give it a full name");
                self.findings.push(Finding::new(Rule::ShortName, name.span(), message));
            }
        }
    }
}

fn argument_patterns(signature: &Signature) -> impl Iterator<Item = &Pat> {
    signature.inputs.iter().filter_map(|argument| match argument {
        FnArg::Typed(argument) => Some(&*argument.pat),
        FnArg::Receiver(_) => None,
    })
}

/// The patterns of `if let` and of `let` chains.
fn condition_patterns(condition: &Expr) -> Vec<&Pat> {
    let mut patterns = Vec::new();
    let mut pending = vec![condition];
    while let Some(expression) = pending.pop() {
        match expression {
            Expr::Let(node) => patterns.push(&*node.pat),
            Expr::Binary(node) => pending.extend([&*node.left, &*node.right]),
            _ => {}
        }
    }
    patterns
}

struct OneLetterNames<'ast>(Vec<&'ast Ident>);

impl<'ast> Visit<'ast> for OneLetterNames<'ast> {
    fn visit_pat_ident(&mut self, node: &'ast PatIdent) {
        if is_one_letter(&node.ident) {
            self.0.push(&node.ident);
        }
        visit::visit_pat_ident(self, node);
    }
}

/// A capital letter is a constant in a pattern, not a new name.
fn is_one_letter(name: &Ident) -> bool {
    let name = name.to_string();
    name.chars().count() == 1 && name.chars().all(char::is_lowercase)
}

fn collect_last_uses(tokens: TokenStream, last_uses: &mut HashMap<String, usize>) {
    for token in tokens {
        match token {
            TokenTree::Group(group) => collect_last_uses(group.stream(), last_uses),
            TokenTree::Ident(name) => {
                last_uses.insert(name.to_string(), name.span().start().line);
            }
            _ => {}
        }
    }
}
