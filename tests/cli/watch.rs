//! `--watch`: checks again after a change.

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::Duration;

use crate::workspace::{PROGRAM, workspace, write};

const PATIENCE: Duration = Duration::from_secs(30);

struct Watcher {
    process: Child,
    lines: Receiver<String>,
}

impl Watcher {
    fn start(directory: &Path) -> Self {
        let mut command = Command::new(PROGRAM);
        command.current_dir(directory).arg("--watch").stdout(Stdio::null()).stderr(Stdio::piped());
        let mut process = command.spawn().unwrap();
        let output = BufReader::new(process.stderr.take().unwrap());
        let (sender, lines) = channel();
        thread::spawn(move || {
            for line in output.lines().map_while(Result::ok) {
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        Self { process, lines }
    }

    /// Fails instead of waiting forever.
    #[track_caller]
    fn wait_for(&self, text: &str) {
        while !self.lines.recv_timeout(PATIENCE).unwrap_or_else(|_| panic!("no `{text}`")).contains(text) {}
    }
}

impl Drop for Watcher {
    fn drop(&mut self) {
        self.process.kill().unwrap();
        self.process.wait().unwrap();
    }
}

#[test]
fn changes_in_files_and_settings_start_a_new_check() {
    let directory = workspace("watch");
    write(&directory, "a.rs", "fn a() {}\n");
    let watcher = Watcher::start(&directory);
    watcher.wait_for("1 files checked, 0 findings");

    write(&directory, "a.rs", "fn a() { b.2; }\n");
    watcher.wait_for("1 files checked, 1 findings");

    write(&directory, "new.rs", "fn a() {}\n");
    watcher.wait_for("2 files checked, 1 findings");

    write(&directory, "limpid-lint.toml", "[rules.nonsense]\n");
    watcher.wait_for("error: ");
    write(&directory, "limpid-lint.toml", "[rules.magic-index]\nmax = 2\n");
    watcher.wait_for("2 files checked, 0 findings");
}
