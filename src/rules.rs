//! The list of rules. Each rule walks the syntax tree on its own, in its own module.

use std::fmt;

use serde::Deserialize;

use crate::finding::Finding;
use long_chain::CountedLinks;

mod large_test_module;
mod long_chain;
pub mod macro_arguments;
mod magic_index;
mod positional_bool;
#[cfg(test)]
mod test_support;

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
#[serde(rename_all = "kebab-case")]
pub enum Rule {
    PositionalBool,
    MagicIndex,
    LargeTestModule,
    LongMethodChain,
    LongClosureChain,
    UnusedAllow,
}

/// The settings a rule needs while it runs.
pub struct RuleOptions {
    pub max: usize,
    /// Only for [`Rule::LongMethodChain`]: chains that begin with one of these calls are fine.
    pub allowed_starts: Vec<String>,
}

impl Rule {
    pub const ALL: [Self; 6] = [
        Self::PositionalBool,
        Self::MagicIndex,
        Self::LargeTestModule,
        Self::LongMethodChain,
        Self::LongClosureChain,
        Self::UnusedAllow,
    ];

    /// The name used in reports, in the configuration file and in silencing comments.
    pub fn name(self) -> &'static str {
        match self {
            Self::PositionalBool => "positional-bool",
            Self::MagicIndex => "magic-index",
            Self::LargeTestModule => "large-test-module",
            Self::LongMethodChain => "long-method-chain",
            Self::LongClosureChain => "long-closure-chain",
            Self::UnusedAllow => "unused-allow",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|rule| rule.name() == name)
    }

    /// What the threshold of this rule counts.
    pub fn limit_meaning(self) -> &'static str {
        match self {
            Self::PositionalBool => "true/false literals allowed in one call",
            Self::MagicIndex => "largest index allowed without a name",
            Self::LargeTestModule => "lines allowed in an inline test module",
            Self::LongMethodChain => "method calls allowed in one chain",
            Self::LongClosureChain => "calls taking a closure allowed in one chain",
            Self::UnusedAllow => "rule names without effect allowed in one comment",
        }
    }

    pub fn default_max(self) -> usize {
        match self {
            Self::PositionalBool | Self::MagicIndex | Self::UnusedAllow => 0,
            Self::LargeTestModule => 50,
            Self::LongMethodChain => 6,
            Self::LongClosureChain => 3,
        }
    }

    /// Tests index into small, known data all the time, so a magic index is mostly noise there.
    pub fn includes_tests_by_default(self) -> bool {
        self != Self::MagicIndex
    }

    pub fn check(self, file: &syn::File, options: &RuleOptions) -> Vec<Finding> {
        let max = options.max;
        match self {
            Self::PositionalBool => positional_bool::check(file, max),
            Self::MagicIndex => magic_index::check(file, max),
            Self::LargeTestModule => large_test_module::check(file, max),
            Self::LongMethodChain => long_chain::check(file, options, CountedLinks::Methods),
            Self::LongClosureChain => long_chain::check(file, options, CountedLinks::Closures),
            // Known only after the other rules ran: see `Silences::without_effect`.
            Self::UnusedAllow => Vec::new(),
        }
    }
}

impl fmt::Display for Rule {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.pad(self.name())
    }
}
