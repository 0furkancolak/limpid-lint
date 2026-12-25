//! The texts behind `--explain RULE`.

use std::io::{self, Write};

use crate::config::DEFAULT_ALLOWED_STARTS;
use crate::rules::{Activation, Rule};

struct Explanation {
    reason: &'static str,
    reported: &'static str,
    better: &'static str,
}

pub fn write(output: &mut impl Write, rule: Rule) -> io::Result<()> {
    let Explanation { reason, reported, better } = explanation(rule);
    writeln!(output, "{rule}\n\n{reason}\n")?;
    writeln!(output, "Reported:\n{}\nBetter:\n{}", indent(reported), indent(better))?;
    writeln!(output, "Settings in limpid-lint.toml, with their defaults:")?;
    writeln!(output, "    [rules.{rule}]")?;
    let is_default = rule.activation() == Activation::Default;
    let hint = if is_default { "" } else { "  # naming the rule in the file is enough to turn it on" };
    writeln!(output, "    enabled = {is_default}{hint}")?;
    writeln!(output, "    level = \"error\"  # or \"warn\": reported, but the exit code stays 0")?;
    writeln!(output, "    max = {}  # {}", rule.default_max(), rule.limit_meaning())?;
    writeln!(output, "    include-tests = {}", rule.includes_tests_by_default())?;
    if rule == Rule::LongMethodChain {
        writeln!(output, "    allowed-starts = {DEFAULT_ALLOWED_STARTS:?}")?;
    }
    writeln!(output, "\nTo silence it in one place:\n    // limpid-lint: allow({rule})")
}

/// Why the rule exists, in one paragraph.
pub fn reason(rule: Rule) -> String {
    explanation(rule).reason.replace('\n', " ")
}

fn indent(text: &str) -> String {
    text.lines().map(|line| format!("    {line}\n")).collect()
}

fn explanation(rule: Rule) -> Explanation {
    match rule {
        Rule::PositionalBool => Explanation {
            reason: "A bare true or false in a call does not tell the reader what it switches on.",
            reported: "render(page, true);",
            better: "render(page, Mode::Draft);",
        },
        Rule::MagicIndex => Explanation {
            reason: "A number does not tell what is stored there. `.0` and `[0]` are always allowed.",
            reported: "let city = fields[4];",
            better: "const CITY: usize = 4;\nlet city = fields[CITY];",
        },
        Rule::LargeTestModule => Explanation {
            reason: "A long test module hides the code around it.",
            reported: "#[cfg(test)]\nmod tests {\n    // hundreds of lines\n}",
            better: "#[cfg(test)]\nmod tests;",
        },
        Rule::LongMethodChain => Explanation {
            reason: "Every link of a chain has to be kept in mind until its end.\n\
                     The same method called several times in a row counts once.\n\
                     A chain that begins with one of `allowed-starts` is not reported at all.",
            reported: "text.trim().lines().rev().skip(1).step_by(2).take(9).last()",
            better: "let newest_first = text.trim().lines().rev().skip(1);\n\
                     newest_first.step_by(2).take(9).last()",
        },
        Rule::LongClosureChain => Explanation {
            reason: "Several closures in one chain are several functions without a name.",
            reported: "items.iter().map(|a| ..).filter(|b| ..).map(|c| ..).any(|d| ..)",
            better: "let prices = items.iter().map(|item| ..).filter(|price| ..);\nprices.map(|..| ..).any(|..| ..)",
        },
        Rule::LongMatchArm => Explanation {
            reason: "A match arm that needs scrolling hides the other arms.",
            reported: "Event::Key(key) => {\n    // more than 20 lines\n}",
            better: "Event::Key(key) => handle_key(key),",
        },
        Rule::LongCondition => Explanation {
            reason: "The reader has to evaluate every part to know what is being asked.",
            reported: "if a.is_file() && a.len() > 0 && !seen && (forced || is_new) {}",
            better: "let has_content = a.is_file() && a.len() > 0;\n\
                     let is_wanted = !seen && (forced || is_new);\n\
                     if has_content && is_wanted {}",
        },
        Rule::NegatedName => Explanation {
            reason: "A negative bool name turns every negation into a double one.\n\
                     Names required by a trait are not reported.",
            reported: "if !is_not_ready {}",
            better: "if is_ready {}",
        },
        Rule::ShortName => Explanation {
            reason: "A one-letter name is fine for a few lines, but not when its meaning has to be\n\
                     remembered. Counted from the line that introduces the name to its last use.",
            reported: "let n = count(items);\n// more than 15 lines\nprint(n);",
            better: "let item_count = count(items);",
        },
        Rule::LargeTupleReturn => Explanation {
            reason: "The caller cannot tell which value is which.\n\
                     Return types required by a trait are not reported.",
            reported: "fn size(&self) -> (u32, u32, u32, u32)",
            better: "fn size(&self) -> Rectangle",
        },
        Rule::CommentedOutCode => Explanation {
            reason: "Code in a comment is neither compiled nor tested, and git remembers it anyway.\n\
                     Doc comments, /* */ comments and comments with a ``` fence are not checked.",
            reported: "// let total = sum(prices);",
            better: "Delete the comment.",
        },
        Rule::UnusedAllow => Explanation {
            reason: "A silencing comment that silences nothing misleads the reader and could hide a later\n\
                     problem. Comments for a rule that is switched off are not judged.",
            reported: "// limpid-lint: allow(magic-index)\nlet city = fields[CITY];",
            better: "let city = fields[CITY];",
        },
    }
}
