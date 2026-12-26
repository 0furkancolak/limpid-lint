//! `--completions SHELL`.

use crate::workspace::{CLEAN, FAILED, run, stdout, workspace};
#[cfg(unix)]
use crate::workspace::{git, stderr, write};

#[test]
fn every_shell_gets_a_script_with_all_options() {
    let directory = workspace("completions");
    for shell in ["bash", "zsh", "fish"] {
        let output = run(&directory, &["--completions", shell]);
        assert_eq!(output.status.code(), Some(CLEAN));
        for word in ["write-baseline", "since", "commented-out-code", "sarif"] {
            assert!(stdout(&output).contains(word), "no {word} for {shell}");
        }
    }
    assert_eq!(run(&directory, &["--completions", "tcsh"]).status.code(), Some(FAILED));
}

/// What bash offers for the last of `words`.
#[cfg(unix)]
fn bash_completions(directory: &std::path::Path, words: &str) -> Vec<String> {
    let script = format!(
        "source ./script && COMP_WORDS=({words}) && COMP_CWORD=$((${{#COMP_WORDS[@]}} - 1)) \
         && _limpid_lint && printf '%s\\n' \"${{COMPREPLY[@]}}\""
    );
    let output =
        std::process::Command::new("bash").args(["-c", &script]).current_dir(directory).output().unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    stdout(&output).split_whitespace().map(str::to_owned).collect()
}

#[cfg(unix)]
#[test]
fn bash_completes_options_and_their_values() {
    let directory = workspace("completions_bash");
    git(&directory, &["init", "-q", "-b", "trunk"]);
    git(&directory, &["commit", "-q", "--allow-empty", "-m", "start"]);
    write(&directory, "script", stdout(&run(&directory, &["--completions", "bash"])));

    assert_eq!(bash_completions(&directory, "limpid-lint --st"), ["--stats"]);
    assert_eq!(bash_completions(&directory, "limpid-lint --format js"), ["json"]);
    assert_eq!(bash_completions(&directory, "limpid-lint --format = s"), ["sarif"]);
    assert_eq!(bash_completions(&directory, "limpid-lint --explain magic"), ["magic-index"]);
    assert_eq!(bash_completions(&directory, "limpid-lint --since tr"), ["trunk"]);
    assert!(bash_completions(&directory, "limpid-lint --baseline x").is_empty());
}
