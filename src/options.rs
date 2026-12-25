//! The command-line options, described once for `--help` and for shell completions.

pub struct CommandLineOption {
    pub long: &'static str,
    pub short: Option<&'static str>,
    pub value: Value,
    pub help: &'static str,
}

/// What an option expects behind its name.
#[derive(Clone, Copy, PartialEq)]
pub enum Value {
    Nothing,
    File,
    Format,
    Rule,
    Shell,
    Reference,
}

impl Value {
    pub fn placeholder(self) -> &'static str {
        match self {
            Self::Nothing => "",
            Self::File => "FILE",
            Self::Format => "FORMAT",
            Self::Rule => "RULE",
            Self::Shell => "SHELL",
            Self::Reference => "REF",
        }
    }
}

pub const ALL: [CommandLineOption; 14] = [
    with_value("--config", Value::File, "use FILE instead of the nearest limpid-lint.toml"),
    flag("--changed", "check only files staged in git, with their staged content"),
    with_value("--since", Value::Reference, "check only files that changed since the branch left REF"),
    with_value("--format", Value::Format, "how to print findings; pretty at a terminal, else text"),
    with_value("--baseline", Value::File, "hide the findings that are listed in FILE"),
    with_value("--write-baseline", Value::File, "write the current findings to FILE"),
    flag("--stats", "print the number of findings per rule and per file"),
    flag("--diff", "show what --fix would change"),
    flag("--fix", "remove silencing comments that have no effect"),
    flag("--watch", "check again whenever a file changes"),
    with_value("--explain", Value::Rule, "say why a rule exists and how to set it"),
    with_value("--completions", Value::Shell, "print a completion script for SHELL"),
    CommandLineOption { short: Some("-h"), ..flag("--help", "print this text") },
    CommandLineOption { short: Some("-V"), ..flag("--version", "print the version") },
];

const fn flag(long: &'static str, help: &'static str) -> CommandLineOption {
    with_value(long, Value::Nothing, help)
}

const fn with_value(long: &'static str, value: Value, help: &'static str) -> CommandLineOption {
    CommandLineOption { long, short: None, value, help }
}

pub fn takes_value(name: &str) -> bool {
    ALL.iter().any(|option| option.long == name && option.value != Value::Nothing)
}
