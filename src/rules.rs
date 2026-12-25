//! The list of rules. Each rule walks the syntax tree on its own, in its own module.

use std::fmt;

use serde::Deserialize;

use crate::finding::Finding;
use crate::source::ParsedSource;
use long_chain::CountedLinks;

mod commented_out_code;
mod large_test_module;
mod large_tuple_return;
mod long_chain;
mod long_condition;
mod long_match_arm;
pub mod macro_arguments;
mod magic_index;
mod negated_name;
mod positional_bool;
mod short_name;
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
    LongMatchArm,
    LongCondition,
    NegatedName,
    ShortName,
    LargeTupleReturn,
    CommentedOutCode,
}

/// Whether a rule runs in a project whose settings do not mention it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Activation {
    Default,
    /// Rules added later stay silent until a project asks for them, so an update of this program
    /// does not suddenly fail a build that used to pass.
    OnRequest,
}

/// The settings a rule needs while it runs.
pub struct RuleOptions {
    pub max: usize,
    /// Only for [`Rule::LongMethodChain`]: chains that begin with one of these calls are fine.
    pub allowed_starts: Vec<String>,
}

/// What does not change about a rule.
struct Profile {
    name: &'static str,
    activation: Activation,
    default_max: usize,
    /// What the threshold counts.
    limit_meaning: &'static str,
}

impl Rule {
    pub const ALL: [Self; 12] = [
        Self::PositionalBool,
        Self::MagicIndex,
        Self::LargeTestModule,
        Self::LongMethodChain,
        Self::LongClosureChain,
        Self::UnusedAllow,
        Self::LongMatchArm,
        Self::LongCondition,
        Self::NegatedName,
        Self::ShortName,
        Self::LargeTupleReturn,
        Self::CommentedOutCode,
    ];

    fn profile(self) -> Profile {
        use Activation::{Default, OnRequest};
        let (name, activation, default_max, limit_meaning) = match self {
            Self::PositionalBool => {
                ("positional-bool", Default, 0, "true/false literals allowed in one call")
            }
            Self::MagicIndex => ("magic-index", Default, 0, "largest index allowed without a name"),
            Self::LargeTestModule => {
                ("large-test-module", Default, 50, "lines allowed in an inline test module")
            }
            Self::LongMethodChain => ("long-method-chain", Default, 6, "method calls allowed in one chain"),
            Self::LongClosureChain => {
                ("long-closure-chain", Default, 3, "calls taking a closure allowed in one chain")
            }
            Self::UnusedAllow => {
                ("unused-allow", Default, 0, "rule names without effect allowed in one comment")
            }
            Self::LongMatchArm => ("long-match-arm", OnRequest, 20, "lines allowed in one match arm"),
            Self::LongCondition => ("long-condition", OnRequest, 3, "`&&` and `||` allowed in one condition"),
            Self::NegatedName => ("negated-name", OnRequest, 0, "negative words allowed in a bool name"),
            Self::ShortName => ("short-name", OnRequest, 15, "lines a one-letter name may stay in use"),
            Self::LargeTupleReturn => {
                ("large-tuple-return", OnRequest, 3, "values allowed in a returned tuple")
            }
            Self::CommentedOutCode => {
                ("commented-out-code", OnRequest, 0, "lines of code allowed in one comment")
            }
        };
        Profile { name, activation, default_max, limit_meaning }
    }

    /// The name used in reports, in the configuration file and in silencing comments.
    pub fn name(self) -> &'static str {
        self.profile().name
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|rule| rule.name() == name)
    }

    pub fn activation(self) -> Activation {
        self.profile().activation
    }

    pub fn limit_meaning(self) -> &'static str {
        self.profile().limit_meaning
    }

    pub fn default_max(self) -> usize {
        self.profile().default_max
    }

    /// Tests index into small, known data all the time, so a magic index is mostly noise there.
    pub fn includes_tests_by_default(self) -> bool {
        self != Self::MagicIndex
    }

    pub fn check(self, source: &ParsedSource<'_>, options: &RuleOptions) -> Vec<Finding> {
        let max = options.max;
        let file = &source.ast;
        match self {
            Self::PositionalBool => positional_bool::check(file, max),
            Self::MagicIndex => magic_index::check(file, max),
            Self::LargeTestModule => large_test_module::check(file, max),
            Self::LongMethodChain => long_chain::check(file, options, CountedLinks::Methods),
            Self::LongClosureChain => long_chain::check(file, options, CountedLinks::Closures),
            // Known only after the other rules ran: see `Silences::without_effect`.
            Self::UnusedAllow => Vec::new(),
            Self::LongMatchArm => long_match_arm::check(file, max),
            Self::LongCondition => long_condition::check(file, max),
            Self::NegatedName => negated_name::check(file, max),
            Self::ShortName => short_name::check(file, max),
            Self::LargeTupleReturn => large_tuple_return::check(file, max),
            Self::CommentedOutCode => commented_out_code::check(source, max),
        }
    }
}

impl fmt::Display for Rule {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.pad(self.name())
    }
}
