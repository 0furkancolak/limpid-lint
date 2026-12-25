//! Writing to the terminal without failing when nobody reads it.

use std::fmt;
use std::io::{self, BufWriter, ErrorKind, StdoutLock, Write};

/// Whether somebody still reads our output.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reading {
    Continues,
    Stopped,
}

/// `limpid-lint | head` closes our output early; that is not a failure.
pub fn print(
    write: impl FnOnce(&mut BufWriter<StdoutLock<'static>>) -> io::Result<()>,
) -> Result<Reading, String> {
    let mut output = BufWriter::new(io::stdout().lock());
    match write(&mut output).and_then(|()| output.flush()) {
        Ok(()) => Ok(Reading::Continues),
        Err(error) if error.kind() == ErrorKind::BrokenPipe => Ok(Reading::Stopped),
        Err(error) => Err(format!("cannot write the report: {error}")),
    }
}

/// Writes a line to stderr. `eprintln!` would panic when stderr is closed or full; the exit code
/// still tells the result, so a lost status line is not worth stopping for.
pub fn print_status(line: fmt::Arguments<'_>) {
    let _ = writeln!(io::stderr(), "{line}");
}
