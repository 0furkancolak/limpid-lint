//! `render(page, true)`: the reader cannot tell what `true` switches on.

use proc_macro2::Span;
use syn::punctuated::Punctuated;
use syn::visit::{self, Visit};
use syn::{Expr, ExprCall, ExprLit, ExprMethodCall, Lit, Macro, Token};

use super::{Rule, macro_arguments};
use crate::finding::Finding;

#[cfg(test)]
mod tests;

type Arguments = Punctuated<Expr, Token![,]>;

/// Standard library functions where the literal is plain data, not a switch.
const TAKES_BOOL_AS_DATA: [&str; 13] = [
    "compare_exchange",
    "compare_exchange_weak",
    "fetch_and",
    "fetch_or",
    "fetch_xor",
    "fold",
    "insert",
    "map_or",
    "replace",
    "resize",
    "store",
    "swap",
    "try_fold",
];

/// `Cell::new(true)` and `drop(true)` treat any value the same way.
const TAKES_ANY_VALUE: [&str; 4] = ["new", "from", "drop", "black_box"];

/// `set_visible(true)` already says what the value means.
const NAMES_ITS_VALUE: [&str; 2] = ["set_", "with_"];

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
    fn visit_expr_call(&mut self, node: &'ast ExprCall) {
        let callee = function_name(&node.func);
        let is_explained = node.args.len() == 1 && callee.as_deref().is_some_and(explains_single_value);
        if !is_explained {
            self.check_arguments(callee.as_deref(), &node.args);
        }
        visit::visit_expr_call(self, node);
    }

    fn visit_expr_method_call(&mut self, node: &'ast ExprMethodCall) {
        // With one argument the method name labels it: `options.append(true)`.
        if node.args.len() > 1 {
            self.check_arguments(Some(&node.method.to_string()), &node.args);
        }
        visit::visit_expr_method_call(self, node);
    }

    fn visit_macro(&mut self, node: &'ast Macro) {
        macro_arguments::visit(self, node);
    }
}

impl Visitor {
    fn check_arguments(&mut self, callee: Option<&str>, arguments: &Arguments) {
        if callee.is_some_and(|name| TAKES_BOOL_AS_DATA.contains(&name)) {
            return;
        }
        let literals: Vec<Span> = arguments.iter().filter_map(bool_literal_span).collect();
        let Some(&first) = literals.first() else {
            return;
        };
        if literals.len() > self.max {
            let callee = callee.map_or("this call".to_owned(), |name| format!("`{name}`"));
            let message =
                format!("{callee} gets a bare true/false; pass an enum variant or a named constant instead");
            self.findings.push(Finding::new(Rule::PositionalBool, first, message));
        }
    }
}

fn function_name(function: &Expr) -> Option<String> {
    match function {
        Expr::Path(path) => path.path.segments.last().map(|segment| segment.ident.to_string()),
        _ => None,
    }
}

fn explains_single_value(callee: &str) -> bool {
    // A capital letter means a tuple struct or enum variant: `Some(true)`, `Value::Bool(true)`.
    callee.starts_with(char::is_uppercase)
        || TAKES_ANY_VALUE.contains(&callee)
        || NAMES_ITS_VALUE.iter().any(|prefix| callee.starts_with(prefix))
}

fn bool_literal_span(argument: &Expr) -> Option<Span> {
    match argument {
        Expr::Lit(ExprLit { lit: Lit::Bool(literal), .. }) => Some(literal.span),
        _ => None,
    }
}
