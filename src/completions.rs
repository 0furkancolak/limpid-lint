//! Completion scripts for shells, generated from the table of options.

use std::fmt::Write as _;
use std::io::{self, Write};

use crate::options::{self, CommandLineOption, Value};
use crate::report::Format;
use crate::rules::Rule;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shell {
    Bash,
    Zsh,
    Fish,
}

const LIST_REFERENCES: &str = "git for-each-ref --format=\"%(refname:short)\" 2>/dev/null";

impl Shell {
    const ALL: [Self; 3] = [Self::Bash, Self::Zsh, Self::Fish];

    fn name(self) -> &'static str {
        match self {
            Self::Bash => "bash",
            Self::Zsh => "zsh",
            Self::Fish => "fish",
        }
    }

    pub fn from_name(name: &str) -> Result<Self, String> {
        let shell = Self::ALL.into_iter().find(|shell| shell.name() == name);
        shell.ok_or_else(|| {
            format!("unknown shell `{name}`, expected one of: {}", Self::ALL.map(Self::name).join(", "))
        })
    }

    pub fn write_script(self, output: &mut impl Write) -> io::Result<()> {
        let script = match self {
            Self::Bash => bash(),
            Self::Zsh => zsh(),
            Self::Fish => fish(),
        };
        output.write_all(script.as_bytes())
    }
}

/// The words an option accepts, if they are known in advance.
fn words(value: Value) -> Option<String> {
    match value {
        Value::Format => Some(Format::NAMED.map(Format::name).join(" ")),
        Value::Rule => Some(Rule::ALL.map(Rule::name).join(" ")),
        Value::Shell => Some(Shell::ALL.map(Shell::name).join(" ")),
        Value::Nothing | Value::File | Value::Reference => None,
    }
}

/// Uses only what bash 3.2 knows, because macOS still ships it.
fn bash() -> String {
    let mut cases = String::new();
    for option in &options::ALL {
        let candidates = match option.value {
            Value::Nothing => continue,
            // An empty answer makes bash fall back to file names.
            Value::File => None,
            Value::Reference => Some(format!("$({LIST_REFERENCES})")),
            Value::Format | Value::Rule | Value::Shell => words(option.value),
        };
        let action = candidates
            .map(|words| format!("COMPREPLY=($(compgen -W \"{words}\" -- \"$current\")); "))
            .unwrap_or_default();
        // Writing to a `String` cannot fail.
        let _ = writeln!(cases, "        {}) {action}return ;;", option.long);
    }
    let names = options::ALL.iter().flat_map(|option| option.short.into_iter().chain([option.long]));
    let names = names.collect::<Vec<_>>().join(" ");
    format!(
        r#"_limpid_lint() {{
    local current="${{COMP_WORDS[COMP_CWORD]}}" previous="${{COMP_WORDS[COMP_CWORD-1]}}"
    COMPREPLY=()
    # Bash splits `--format=json` into three words.
    if [ "$current" = "=" ]; then
        current=""
    elif [ "$previous" = "=" ]; then
        previous="${{COMP_WORDS[COMP_CWORD-2]}}"
    fi
    case "$previous" in
{cases}    esac
    case "$current" in
        -*) COMPREPLY=($(compgen -W "{names}" -- "$current")) ;;
    esac
}}
complete -o default -F _limpid_lint limpid-lint
"#
    )
}

fn zsh() -> String {
    let mut arguments = String::new();
    for option in &options::ALL {
        let _ = writeln!(arguments, "        {} \\", zsh_argument(option));
    }
    // The last lines let the script work both from a directory in `fpath` and with `source`.
    format!(
        "#compdef limpid-lint

_limpid-lint_references() {{
    compadd -- ${{(f)\"$({LIST_REFERENCES})\"}}
}}

_limpid-lint() {{
    _arguments \\
{arguments}        '*:path:_files'
}}

if [ \"$funcstack[1]\" = \"_limpid-lint\" ]; then
    _limpid-lint \"$@\"
else
    compdef _limpid-lint limpid-lint
fi
"
    )
}

fn zsh_argument(option: &CommandLineOption) -> String {
    let CommandLineOption { long, short, value, help } = option;
    let placeholder = value.placeholder();
    let action = match value {
        Value::Nothing => {
            return match short {
                Some(short) => format!("'({short} {long})'{{{short},{long}}}'[{help}]'"),
                None => format!("'{long}[{help}]'"),
            };
        }
        Value::File => "_files".to_owned(),
        Value::Reference => "_limpid-lint_references".to_owned(),
        Value::Format | Value::Rule | Value::Shell => format!("({})", words(*value).unwrap_or_default()),
    };
    format!("'{long}=[{help}]:{placeholder}:{action}'")
}

fn fish() -> String {
    let mut script = String::new();
    for CommandLineOption { long, short, value, help } in &options::ALL {
        let long = long.trim_start_matches('-');
        let _ = write!(script, "complete -c limpid-lint -l {long}");
        if let Some(short) = short {
            let _ = write!(script, " -s {}", short.trim_start_matches('-'));
        }
        let arguments = match value {
            Value::Nothing => String::new(),
            Value::File => " -r -F".to_owned(),
            Value::Reference => format!(" -x -a '({LIST_REFERENCES})'"),
            Value::Format | Value::Rule | Value::Shell => {
                format!(" -x -a '{}'", words(*value).unwrap_or_default())
            }
        };
        let _ = writeln!(script, "{arguments} -d '{help}'");
    }
    script
}
