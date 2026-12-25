//! `--watch`: checks again whenever a file, a settings file or the baseline changes.
//!
//! Asking for sizes and times a few times per second works the same on every system and needs
//! no further dependency.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, SystemTime};

use crate::app;
use crate::check::{self, Origin, Target};
use crate::cli::CheckOptions;
use crate::output::{Reading, print_status};

const POLL_INTERVAL: Duration = Duration::from_millis(500);

/// What is compared to notice a change. `None` stands for a file that cannot be looked at.
type Stamp = Option<(u64, SystemTime)>;

/// The error is part of the state: a settings file that breaks or is repaired is a change.
type State = Result<BTreeMap<PathBuf, Stamp>, String>;

/// Runs until the user stops the program or nobody reads the report any more.
pub fn run(options: &CheckOptions) -> Result<(), String> {
    let origin = Origin::open(&options.selection)?;
    let mut last_state = None;
    loop {
        let targets = check::load_targets(options, &origin);
        let state = state(&targets, options);
        if last_state.as_ref() != Some(&state) {
            if report(options, &origin, targets)? == Reading::Stopped {
                return Ok(());
            }
            last_state = Some(state);
        }
        thread::sleep(POLL_INTERVAL);
    }
}

fn report(
    options: &CheckOptions,
    origin: &Origin,
    targets: Result<Vec<Target>, String>,
) -> Result<Reading, String> {
    // A mistake in a settings file is shown, and corrected while the program keeps running.
    let result = targets.and_then(|targets| app::baseline(options).map(|baseline| (targets, baseline)));
    let reading = match result {
        Ok((targets, baseline)) => app::check_and_print(options, origin, &targets, baseline)?.reading,
        Err(message) => {
            print_status(format_args!("error: {message}"));
            Reading::Continues
        }
    };
    print_status(format_args!("waiting for changes, stop with Ctrl+C\n"));
    Ok(reading)
}

fn state(targets: &Result<Vec<Target>, String>, options: &CheckOptions) -> State {
    let targets = targets.as_ref().map_err(Clone::clone)?;
    let sources = targets.iter().flat_map(|target| target.discovery.files.iter()).map(|file| &file.absolute);
    let settings = targets.iter().filter_map(|target| target.project.config_file.as_ref());
    let watched = sources.chain(settings).chain(&options.baseline);
    Ok(watched.map(|path| (path.clone(), stamp(path))).collect())
}

fn stamp(path: &Path) -> Stamp {
    let metadata = path.metadata().ok()?;
    Some((metadata.len(), metadata.modified().ok()?))
}
