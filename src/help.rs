//! The text behind `--help`.

use std::io::{self, Write};

use crate::options;
use crate::report::Format;
use crate::rules::{Activation, Rule};

pub fn write(output: &mut impl Write) -> io::Result<()> {
    writeln!(output, "Finds hard-to-read Rust patterns that Clippy does not report.\n")?;
    writeln!(output, "Usage: limpid-lint [OPTION]... [PATH]...")?;
    writeln!(output, "       limpid-lint init\n")?;
    writeln!(output, "PATH is a file or a directory, the current directory by default.")?;
    writeln!(output, "`init` writes a limpid-lint.toml with every setting to the current directory.\n")?;
    writeln!(output, "Options:")?;
    for option in &options::ALL {
        let short = option.short.map(|short| format!("{short}, ")).unwrap_or_default();
        let usage = format!("{short}{} {}", option.long, option.value.placeholder());
        writeln!(output, "  {usage:<23}{}", option.help)?;
    }
    writeln!(output, "\nFormats: {}", Format::NAMED.map(Format::name).join(", "))?;
    write_rules(output)?;
    writeln!(output, "\nmagic-index skips test code unless the settings say `include-tests = true`.")?;
    writeln!(output, "To silence a rule: // limpid-lint: allow(rule-name)")?;
    writeln!(output, "Exit code: 0 clean or only warnings, 1 findings, 2 something could not be checked")
}

fn write_rules(output: &mut impl Write) -> io::Result<()> {
    let groups = [
        (Activation::Default, "Rules and their default `max`:"),
        (Activation::OnRequest, "Rules that run only when the settings file names them:"),
    ];
    for (activation, title) in groups {
        writeln!(output, "\n{title}")?;
        for rule in Rule::ALL.into_iter().filter(|rule| rule.activation() == activation) {
            writeln!(output, "  {rule:<20}{:>3}  {}", rule.default_max(), rule.limit_meaning())?;
        }
    }
    Ok(())
}
