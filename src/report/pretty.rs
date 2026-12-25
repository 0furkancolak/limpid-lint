//! The report for people at a terminal, with the source line and a marker below it.

use std::io::{self, Write};

use super::{Report, ReportedFinding};
use crate::config::Level;

#[cfg(test)]
mod tests;

const TAB_WIDTH: usize = 4;

/// Longer lines would wrap and move the marker away from what it points at.
const MAX_SHOWN_COLUMNS: usize = 160;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Colors {
    On,
    Off,
}

/// Terminal colour codes.
#[derive(Clone, Copy)]
enum Style {
    Error = 31,
    Warning = 33,
    Frame = 34,
}

pub fn write(report: &Report, output: &mut impl Write, colors: Colors) -> io::Result<()> {
    for reported in &report.findings {
        write_finding(reported, output, colors)?;
    }
    Ok(())
}

fn write_finding(reported: &ReportedFinding, output: &mut impl Write, colors: Colors) -> io::Result<()> {
    let ReportedFinding { path, finding, level, code } = reported;
    let (style, name) = match level {
        Level::Error => (Style::Error, "error"),
        Level::Warn => (Style::Warning, "warning"),
    };
    let line = finding.start.line.to_string();
    let margin = " ".repeat(line.len());
    let bar = paint("|", Style::Frame, colors);

    let title = paint(&format!("{name}[{}]", finding.rule), style, colors);
    writeln!(output, "{title}: {}", finding.message)?;
    let arrow = paint("-->", Style::Frame, colors);
    writeln!(output, "{margin}{arrow} {}:{line}:{}", path.display(), finding.display_column())?;

    if let Some(excerpt) = Excerpt::new(reported, code) {
        let marker = paint(&"^".repeat(excerpt.marker_width), style, colors);
        writeln!(output, "{margin} {bar}")?;
        writeln!(output, "{} {bar} {}", paint(&line, Style::Frame, colors), excerpt.code)?;
        writeln!(output, "{margin} {bar} {}{marker}", " ".repeat(excerpt.marker_start))?;
    }
    writeln!(output)
}

fn paint(text: &str, style: Style, colors: Colors) -> String {
    match colors {
        Colors::On => format!("\x1b[1;{}m{text}\x1b[0m", style as u8),
        Colors::Off => text.to_owned(),
    }
}

/// The source line as it appears on the screen.
struct Excerpt {
    code: String,
    marker_start: usize,
    marker_width: usize,
}

impl Excerpt {
    /// `None` when the marked place is too far to the right to be shown.
    fn new(reported: &ReportedFinding, line: &str) -> Option<Self> {
        let finding = &reported.finding;
        let line_length = line.chars().count();
        let end_column =
            if finding.end.line == finding.start.line { finding.end.column } else { line_length };

        let before: String = line.chars().take(finding.start.column).collect();
        let marked: String = line.chars().take(end_column).skip(finding.start.column).collect();
        let marker_start = printable(&before).chars().count();
        if marker_start >= MAX_SHOWN_COLUMNS || finding.start.column >= line_length {
            return None;
        }
        let marker_width = printable(&marked).chars().count();
        Some(Self {
            code: printable(line).chars().take(MAX_SHOWN_COLUMNS).collect(),
            marker_start,
            marker_width: marker_width.clamp(1, MAX_SHOWN_COLUMNS - marker_start),
        })
    }
}

/// Replaces tabs, and control characters that could change the state of the terminal.
fn printable(text: &str) -> String {
    let text = text.replace('\t', &" ".repeat(TAB_WIDTH));
    text.replace(char::is_control, "\u{fffd}")
}
