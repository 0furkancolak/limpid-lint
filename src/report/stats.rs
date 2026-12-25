//! Counts instead of single findings, to see where cleaning up is worth the most.

use std::collections::BTreeMap;
use std::io::{self, Write};

use super::Report;

const MAX_FILES: usize = 20;

pub fn write(report: &Report, output: &mut impl Write) -> io::Result<()> {
    let rules = report.findings.iter().map(|reported| reported.finding.rule.name().to_owned());
    let files = report.findings.iter().map(|reported| reported.path.display().to_string());
    let rules = most_frequent_first(rules);
    let files = most_frequent_first(files);
    if rules.is_empty() {
        return Ok(());
    }

    writeln!(output, "Findings by rule:")?;
    for (rule, count) in rules {
        writeln!(output, "{count:>7}  {rule}")?;
    }
    writeln!(output, "\nFindings by file:")?;
    for (file, count) in files.iter().take(MAX_FILES) {
        writeln!(output, "{count:>7}  {file}")?;
    }
    if let Some(hidden) = files.len().checked_sub(MAX_FILES).filter(|&hidden| hidden > 0) {
        writeln!(output, "         and {hidden} more files")?;
    }
    Ok(())
}

fn most_frequent_first(names: impl Iterator<Item = String>) -> Vec<(String, usize)> {
    let mut counts = BTreeMap::new();
    for name in names {
        *counts.entry(name).or_default() += 1;
    }
    let mut counts: Vec<(String, usize)> = counts.into_iter().collect();
    // The sort is stable, so equal counts stay in alphabetical order.
    counts.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    counts
}
