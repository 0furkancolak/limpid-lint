//! Writing to the terminal without failing when nobody reads it.

use std::fmt;
use std::io::{self, BufWriter, ErrorKind, StdoutLock, Write};

/// `limpid-lint | head` closes our output early; that is not a failure.
pub fn print(
    write: impl FnOnce(&mut BufWriter<StdoutLock<'static>>) -> io::Result<()>,
) -> Result<(), String> {
    let mut output = BufWriter::new(io::stdout().lock());
    match write(&mut output).and_then(|()| output.flush()) {
        Err(error) if error.kind() != ErrorKind::BrokenPipe => {
            Err(format!("cannot write the report: {error}"))
        }
        _ => Ok(()),
    }
}

/// Writes a line to stderr. `eprintln!` would panic when stderr is closed or full; the exit code
/// still tells the result, so a lost status line is not worth stopping for.
pub fn print_status(line: fmt::Arguments<'_>) {
    let _ = writeln!(io::stderr(), "{line}");
}
