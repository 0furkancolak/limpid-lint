//! `a.map(..).filter(..).and_then(..)...`: every link has to be kept in the reader's head.

use syn::spanned::Spanned;
use syn::visit::Visit;
use syn::{Expr, ExprCall, ExprMethodCall, Macro};

use super::{Rule, RuleOptions, macro_arguments};
use crate::finding::Finding;

#[cfg(test)]
mod tests;

/// Which links of a chain count towards the threshold.
#[derive(Clone, Copy)]
pub enum CountedLinks {
    Methods,
    Closures,
}

pub fn check(file: &syn::File, options: &RuleOptions, counted: CountedLinks) -> Vec<Finding> {
    let mut visitor = Visitor { options, counted, findings: Vec::new() };
    visitor.visit_file(file);
    visitor.findings
}

struct Visitor<'options> {
    options: &'options RuleOptions,
    counted: CountedLinks,
    findings: Vec<Finding>,
}

impl<'ast> Visit<'ast> for Visitor<'_> {
    /// Only the last call of a chain gets here, because the links are walked as a whole below.
    fn visit_expr_method_call(&mut self, node: &'ast ExprMethodCall) {
        let chain = Chain::ending_at(node);
        self.report_if_long(&chain);

        self.visit_expr(chain.root);
        for argument in chain.calls.iter().flat_map(|call| &call.args) {
            self.visit_expr(argument);
        }
    }

    fn visit_macro(&mut self, node: &'ast Macro) {
        macro_arguments::visit(self, node);
    }
}

impl Visitor<'_> {
    fn report_if_long(&mut self, chain: &Chain) {
        let (rule, count, links) = match self.counted {
            CountedLinks::Methods => (Rule::LongMethodChain, chain.method_count(), "method calls"),
            CountedLinks::Closures => (Rule::LongClosureChain, chain.closure_count(), "calls with closures"),
        };
        let is_allowed = self.options.allowed_starts.iter().any(|start| chain.starts_with(start));
        if count > self.options.max && !is_allowed {
            let message =
                format!("{count} {links} in one chain; name an intermediate result or extract a function");
            self.findings.push(Finding::new(rule, chain.root.span(), message));
        }
    }
}

/// The calls of `root.first()?.second().await.third()`, last one first.
struct Chain<'ast> {
    root: &'ast Expr,
    calls: Vec<&'ast ExprMethodCall>,
}

impl<'ast> Chain<'ast> {
    fn ending_at(last_call: &'ast ExprMethodCall) -> Self {
        let mut chain = Self { root: &last_call.receiver, calls: vec![last_call] };
        loop {
            chain.root = match chain.root {
                Expr::MethodCall(call) => {
                    chain.calls.push(call);
                    &call.receiver
                }
                Expr::Try(node) => &node.expr,
                Expr::Await(node) => &node.base,
                Expr::Field(node) => &node.base,
                Expr::Paren(node) => &node.expr,
                _ => return chain,
            };
        }
    }

    /// Whether the chain begins with a call such as `std::process::Command::new(..)`, where `start`
    /// gives the last parts of the name: `Command::new`.
    fn starts_with(&self, start: &str) -> bool {
        let Expr::Call(ExprCall { func, .. }) = self.root else {
            return false;
        };
        let Expr::Path(function) = &**func else {
            return false;
        };
        let mut names = function.path.segments.iter().rev();
        start.rsplit("::").all(|expected| names.next().is_some_and(|name| name.ident == expected))
    }

    /// Repeating one method, as in `command.arg(..).arg(..)`, counts once: it reads like a list.
    fn method_count(&self) -> usize {
        self.calls.chunk_by(|left, right| left.method == right.method).count()
    }

    fn closure_count(&self) -> usize {
        self.calls.iter().filter(|call| takes_closure(call)).count()
    }
}

fn takes_closure(call: &ExprMethodCall) -> bool {
    call.args.iter().any(|argument| matches!(argument, Expr::Closure(_)))
}
