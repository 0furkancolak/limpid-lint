//! `syn` leaves macro input unparsed. Calls such as `println!("{}", pair.1)` still deserve a look.

use syn::punctuated::Punctuated;
use syn::visit::Visit;
use syn::{Expr, Macro, Token};

/// `matches!(value, pattern)`: only the first argument is an expression.
const EXPRESSIONS_BEFORE_PATTERN: usize = 1;

/// Visits the arguments when they read as comma-separated expressions, otherwise does nothing.
pub fn visit<V>(visitor: &mut V, node: &Macro)
where
    V: for<'ast> Visit<'ast>,
{
    let Ok(arguments) = node.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated) else {
        return;
    };
    let expression_count = if takes_pattern(node) { EXPRESSIONS_BEFORE_PATTERN } else { arguments.len() };
    for argument in arguments.iter().take(expression_count) {
        visitor.visit_expr(argument);
    }
}

fn takes_pattern(node: &Macro) -> bool {
    node.path.segments.last().is_some_and(|name| name.ident.to_string().ends_with("matches"))
}
