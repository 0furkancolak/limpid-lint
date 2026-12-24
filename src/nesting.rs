//! Refuses code that is nested so deeply that `syn`, which parses recursively, would overflow the
//! stack and kill the process.
//!
//! The real depth is only known after parsing, so this estimates an upper bound from the tokens:
//! an expression cannot be deeper than the number of tokens it has. Long but flat code passes,
//! because the count starts again wherever a new expression has to begin.

use proc_macro2::{Delimiter, Group, Ident, Punct, Spacing, Span, TokenStream, TokenTree, token_stream};

#[cfg(test)]
mod tests;

const MAX_OPEN_BRACKETS: usize = 256;

/// Limit for one expression together with the unfinished expressions around it.
const MAX_EXPRESSION_TOKENS: usize = 5_000;

/// Returns the place where the code becomes too deep, if there is one.
pub fn find_too_deep(tokens: &TokenStream) -> Option<Span> {
    let mut open_brackets = vec![Bracket::new(tokens.clone())];
    let mut total_tokens = 0;

    while let Some(innermost) = open_brackets.last_mut() {
        total_tokens -= innermost.expression_tokens;
        let Some(token) = innermost.tokens.next() else {
            open_brackets.pop();
            continue;
        };
        innermost.count(&token);
        total_tokens += innermost.expression_tokens;

        if total_tokens > MAX_EXPRESSION_TOKENS || open_brackets.len() > MAX_OPEN_BRACKETS {
            return Some(token.span());
        }
        if let TokenTree::Group(group) = token {
            open_brackets.push(Bracket::new(group.stream()));
        }
    }
    None
}

/// The content of one bracket pair that is still being read.
struct Bracket {
    tokens: token_stream::IntoIter,
    expression_tokens: usize,
    /// `<` without its `>`: a comma in `Map<'a, Map<'a, ...` does not end anything.
    open_angles: usize,
    is_in_closure_parameters: bool,
    previous: Previous,
}

/// What the token before the current one was.
#[derive(Clone, Copy, PartialEq)]
enum Previous {
    /// A value or name is complete, so another one cannot follow in the same expression.
    Operand,
    /// `{}`, which ends most statements and items.
    Block,
    Mark(char),
    /// The first half of the binary `||`, whose second half does not open a closure.
    HalfOr,
    /// Keywords, lifetimes, attributes: something has to follow.
    Unfinished,
}

impl Bracket {
    fn new(tokens: TokenStream) -> Self {
        Self {
            tokens: tokens.into_iter(),
            expression_tokens: 0,
            open_angles: 0,
            is_in_closure_parameters: false,
            previous: Previous::Unfinished,
        }
    }

    fn count(&mut self, token: &TokenTree) {
        self.expression_tokens += 1;
        self.previous = match token {
            TokenTree::Punct(mark) => self.count_mark(mark),
            TokenTree::Ident(word) => self.count_word(word),
            TokenTree::Group(group) => self.classify_group(group),
            TokenTree::Literal(_) => {
                self.end_expression_after_operand();
                Previous::Operand
            }
        };
    }

    fn count_mark(&mut self, mark: &Punct) -> Previous {
        let is_after_operand = matches!(self.previous, Previous::Operand | Previous::Block);
        match (self.previous, mark.as_char()) {
            // `=>` separates a pattern from its value, `#` after a block starts the next item.
            (_, ';') | (Previous::Mark('='), '>') | (Previous::Block, '#') => self.end_expression(),
            (Previous::Mark('-'), '>') => {}
            (_, ',') if !self.is_in_closure_parameters => self.expression_tokens = self.open_angles,
            (_, '<') => self.open_angles += 1,
            (_, '>') => self.open_angles = self.open_angles.saturating_sub(1),
            (_, '|') if self.is_in_closure_parameters => self.is_in_closure_parameters = false,
            (_, '|') if is_after_operand && mark.spacing() == Spacing::Joint => return Previous::HalfOr,
            (Previous::HalfOr, '|') => {}
            (_, '|') if !is_after_operand => self.is_in_closure_parameters = true,
            _ => {}
        }
        Previous::Mark(mark.as_char())
    }

    fn count_word(&mut self, word: &Ident) -> Previous {
        if self.previous == Previous::Mark('\'') {
            return Previous::Unfinished;
        }
        if is_keyword(word) {
            // `else` and `as` continue what the block belongs to.
            if self.previous == Previous::Block && word != "else" && word != "as" {
                self.end_expression();
            }
            return Previous::Unfinished;
        }
        self.end_expression_after_operand();
        Previous::Operand
    }

    fn classify_group(&self, group: &Group) -> Previous {
        match group.delimiter() {
            Delimiter::Brace => Previous::Block,
            Delimiter::Bracket if self.previous == Previous::Mark('#') => Previous::Unfinished,
            _ => Previous::Operand,
        }
    }

    fn end_expression_after_operand(&mut self) {
        if matches!(self.previous, Previous::Operand | Previous::Block) {
            self.end_expression();
        }
    }

    fn end_expression(&mut self) {
        self.expression_tokens = 0;
        self.open_angles = 0;
        self.is_in_closure_parameters = false;
    }
}

/// `syn` refuses to read a keyword as an identifier, which saves a second list of keywords here.
fn is_keyword(word: &Ident) -> bool {
    syn::parse2::<Ident>(TokenTree::from(word.clone()).into()).is_err()
}
