//! One reported problem and where it is.

use proc_macro2::{LineColumn, Span};

use crate::rules::Rule;

#[derive(Debug)]
pub struct Finding {
    pub rule: Rule,
    pub start: LineColumn,
    pub end: LineColumn,
    pub message: String,
}

impl Finding {
    pub fn new(rule: Rule, span: Span, message: String) -> Self {
        Self { rule, start: span.start(), end: span.end(), message }
    }

    /// Editors count columns from one, `proc_macro2` counts them from zero.
    pub fn display_column(&self) -> usize {
        self.start.column + 1
    }
}
