//! Runs the real program on real files.

use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const PROGRAM: &str = env!("CARGO_BIN_EXE_limpid-lint");

const CLEAN: i32 = 0;
const FINDINGS: i32 = 1;
const FAILED: i32 = 2;

/// An empty directory of its own for each test, inside Cargo's build directory.
fn workspace(name: &str) -> PathBuf {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if directory.exists() {
        fs::remove_dir_all(&directory).unwrap();
    }
    fs::create_dir_all(&directory).unwrap();
    directory
}

fn write(directory: &Path, name: &str, text: impl AsRef<[u8]>) {
    let path = directory.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn run(directory: &Path, arguments: &[&str]) -> Output {
    Command::new(PROGRAM).current_dir(directory).args(arguments).output().unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

#[test]
fn its_own_source_is_clean() {
    let output = run(Path::new(env!("CARGO_MANIFEST_DIR")), &[]);
    assert_eq!(output.status.code(), Some(CLEAN), "{}{}", stdout(&output), stderr(&output));
}

#[test]
fn reports_file_line_rule_and_suggestion() {
    let directory = workspace("report");
    write(&directory, "src/lib.rs", "fn a() {\n    draw(1, true);\n    b.2;\n}\n");
    write(&directory, "src/clean.rs", "fn a() {}\n");

    let output = run(&directory, &[]);

    assert_eq!(output.status.code(), Some(FINDINGS));
    let report = stdout(&output);
    let lines: Vec<&str> = report.lines().collect();
    let [first, second] = lines[..] else { panic!("{report}") };
    assert!(first.starts_with("src/lib.rs:2:13: positional-bool: `draw` gets a bare true/false; pass"));
    assert!(second.starts_with("src/lib.rs:3:7: magic-index: tuple field `.2` has no name; destructure"));
    assert!(stderr(&output).contains("2 files checked, 2 findings, 0 errors"));
}

#[test]
fn the_default_config_file_and_an_explicit_one_are_used() {
    let directory = workspace("config");
    write(&directory, "a.rs", "fn a() { b.2; }\n");
    write(&directory, "limpid-lint.toml", "[rules.magic-index]\nenabled = false\n");
    write(&directory, "strict.toml", "[rules.magic-index]\nmax = 1\n");

    assert_eq!(run(&directory, &[]).status.code(), Some(CLEAN));
    assert_eq!(run(&directory, &["--config", "strict.toml"]).status.code(), Some(FINDINGS));
}

#[test]
fn a_broken_config_stops_the_run() {
    let directory = workspace("broken_config");
    write(&directory, "a.rs", "fn a() {}\n");
    write(&directory, "limpid-lint.toml", "[rules.magic-indx]\nmax = 1\n");

    let output = run(&directory, &[]);

    assert_eq!(output.status.code(), Some(FAILED));
    assert!(stderr(&output).contains("magic-indx"));
}

#[cfg(unix)]
#[test]
fn a_config_link_without_a_target_is_an_error() {
    let directory = workspace("dangling_config");
    write(&directory, "a.rs", "fn a() {}\n");
    std::os::unix::fs::symlink("missing.toml", directory.join("limpid-lint.toml")).unwrap();

    let output = run(&directory, &[]);

    assert_eq!(output.status.code(), Some(FAILED));
    assert!(stderr(&output).contains("limpid-lint.toml"));
}

#[test]
fn a_silencing_comment_is_respected() {
    let directory = workspace("silence");
    write(&directory, "a.rs", "// limpid-lint: allow(magic-index)\nfn a() {\n    b.2;\n}\n");
    assert_eq!(run(&directory, &[]).status.code(), Some(CLEAN));
}

#[test]
fn unreadable_files_do_not_hide_findings_in_others() {
    let directory = workspace("broken_input");
    write(&directory, "broken.rs", "fn a( {\n");
    write(&directory, "deep.rs", format!("fn a() {{ {}x }}", "!".repeat(900_000)));
    write(&directory, "found.rs", "fn a() { b.2; }\n");
    write(&directory, "huge.rs", " ".repeat(1024 * 1024 + 1));
    write(&directory, "latin1.rs", b"// \xe7\n");

    let output = run(&directory, &[".", "missing"]);

    assert_eq!(output.status.code(), Some(FAILED));
    assert!(stdout(&output).starts_with("found.rs:1:12: magic-index"));
    let errors = stderr(&output);
    for name in
        ["broken.rs: line 1", "deep.rs: line 1", "huge.rs: larger", "latin1.rs: not valid", "missing: "]
    {
        assert!(errors.contains(name), "no `{name}` in: {errors}");
    }
}

#[test]
fn the_longest_accepted_expression_does_not_overflow_the_stack() {
    let directory = workspace("deep_but_accepted");
    let depth = 4_900;
    write(&directory, "not.rs", format!("fn a() {{ {}x }}", "!".repeat(depth)));
    write(&directory, "assign.rs", format!("fn a() {{ x{} }}", "=x".repeat(depth / 2)));
    write(&directory, "closure.rs", format!("fn a() {{ {}x }}", "||".repeat(depth / 2)));
    write(&directory, "type.rs", format!("type A = {}u8;", "&".repeat(depth)));
    write(
        &directory,
        "generic.rs",
        format!("type A = {}u8{};", "T<'a, ".repeat(depth / 2), ">".repeat(depth / 2)),
    );
    write(&directory, "parameters.rs", format!("fn a() {{ {}x }}", "|a, b| ".repeat(depth / 5)));
    write(&directory, "try.rs", format!("fn a() {{ x{} }}", "?".repeat(depth)));

    let output = run(&directory, &[]);

    assert_eq!(output.status.code(), Some(CLEAN), "{}", stderr(&output));
}

#[test]
fn build_output_and_hidden_directories_are_skipped() {
    let directory = workspace("skipped");
    let problem = "fn a() { b.2; }\n";
    write(&directory, "Cargo.toml", "");
    write(&directory, "target/debug/generated.rs", problem);
    write(&directory, ".cache/old.rs", problem);
    write(&directory, "src/notes.txt", problem);
    assert_eq!(run(&directory, &[]).status.code(), Some(CLEAN));

    write(&directory, "src/target/mod.rs", problem);
    assert!(stdout(&run(&directory, &[])).starts_with("src/target/mod.rs:1:"));
}

#[cfg(unix)]
#[test]
fn a_link_cycle_does_not_trap_the_walk() {
    let directory = workspace("link_cycle");
    write(&directory, "a.rs", "fn a() { b.2; }\n");
    std::os::unix::fs::symlink(&directory, directory.join("again")).unwrap();
    assert_eq!(stdout(&run(&directory, &[])).lines().count(), 1);
}

#[test]
fn a_reader_that_stops_early_is_not_an_error() {
    let directory = workspace("closed_pipe");
    write(&directory, "a.rs", format!("fn a() {{\n{}}}\n", "b.2;\n".repeat(20_000)));

    let mut child = Command::new(PROGRAM)
        .current_dir(&directory)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut first_line = String::new();
    BufReader::new(child.stdout.take().unwrap()).read_line(&mut first_line).unwrap();
    let output = child.wait_with_output().unwrap();

    assert!(first_line.starts_with("a.rs:2:"));
    assert_eq!(output.status.code(), Some(FINDINGS), "{}", stderr(&output));
}

#[test]
fn help_succeeds_and_unknown_options_fail() {
    let directory = workspace("options");
    let help = run(&directory, &["--help"]);
    assert_eq!(help.status.code(), Some(CLEAN));
    assert!(stdout(&help).contains("long-closure-chain"));
    assert_eq!(run(&directory, &["--fix"]).status.code(), Some(FAILED));
}

#[test]
fn indices_in_tests_are_reported_only_on_request() {
    let directory = workspace("test_code");
    write(&directory, "Cargo.toml", "");
    write(&directory, "tests/cli.rs", "fn helper() { b.2; }\n");
    write(&directory, "src/parser/tests.rs", "fn helper() { b.2; }\n");
    write(&directory, "src/lib.rs", "fn a() { b.2; }\n#[cfg(test)]\nmod t {\n    fn b() { b.3; }\n}\n");

    let report = stdout(&run(&directory, &[]));
    assert!(report.starts_with("src/lib.rs:1:"), "{report}");
    assert_eq!(report.lines().count(), 1, "{report}");

    write(&directory, "limpid-lint.toml", "[rules.magic-index]\ninclude-tests = true\n");
    assert_eq!(stdout(&run(&directory, &[])).lines().count(), 4);
}

#[test]
fn a_package_below_a_directory_called_tests_is_not_test_code() {
    let directory = workspace("package_in_tests");
    write(&directory, "tests/package/Cargo.toml", "");
    write(&directory, "tests/package/src/lib.rs", "fn a() { b.2; }\n");
    assert_eq!(run(&directory, &[]).status.code(), Some(FINDINGS));
}

#[test]
fn other_rules_still_check_tests() {
    let directory = workspace("other_rules_in_tests");
    write(&directory, "tests/cli.rs", "fn a() { draw(1, true); }\n");
    assert_eq!(run(&directory, &[]).status.code(), Some(FINDINGS));
}

#[test]
fn each_checked_project_uses_its_own_settings() {
    let directory = workspace("other_project");
    let problem = "fn a() { b.2; }\n";
    write(&directory, "here/a.rs", problem);
    write(&directory, "there/limpid-lint.toml", "[rules.magic-index]\nenabled = false\n");
    write(&directory, "there/src/b.rs", problem);
    let here = directory.join("here");

    for path in ["../there", "../there/src", "../there/src/b.rs"] {
        let output = run(&here, &[path]);
        assert_eq!(output.status.code(), Some(CLEAN), "settings ignored for {path}");
        assert!(stderr(&output).contains("settings: "), "{}", stderr(&output));
    }

    let both = stdout(&run(&here, &[".", "../there"]));
    assert!(both.starts_with("a.rs:1:"), "{both}");
    assert_eq!(both.lines().count(), 1, "{both}");
}

#[test]
fn a_file_named_twice_is_checked_once() {
    let directory = workspace("named_twice");
    write(&directory, "src/a.rs", "fn a() { b.2; }\n");
    let output = run(&directory, &["src", "src/a.rs"]);
    assert!(stderr(&output).contains("1 files checked, 1 findings"), "{}", stderr(&output));
}

#[test]
fn version_names_the_program() {
    let output = run(&workspace("version"), &["--version"]);
    assert_eq!(output.status.code(), Some(CLEAN));
    assert_eq!(stdout(&output), concat!("limpid-lint ", env!("CARGO_PKG_VERSION"), "\n"));
}

/// Runs with a stderr that cannot be written to and checks that the exit codes stay as documented.
fn assert_exit_codes_without_stderr(name: &str, stderr: impl Fn() -> Stdio) {
    let directory = workspace(name);
    write(&directory, "limpid-lint.toml", "");
    write(&directory, "found.rs", "fn a() { b.2; }\n");
    write(&directory, "clean.rs", "fn a() {}\n");
    write(&directory, "broken.rs", "fn a( {\n");

    let cases = [("clean.rs", CLEAN), ("found.rs", FINDINGS), ("broken.rs", FAILED), ("--fix", FAILED)];
    for (argument, expected) in cases {
        let mut command = Command::new(PROGRAM);
        command.current_dir(&directory).arg(argument).stdout(Stdio::null()).stderr(stderr());
        assert_eq!(command.status().unwrap().code(), Some(expected), "for {argument}");
    }
}

#[test]
fn a_closed_stderr_does_not_change_the_exit_code() {
    assert_exit_codes_without_stderr("closed_stderr", || {
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        writer.into()
    });
}

#[cfg(target_os = "linux")]
#[test]
fn a_full_stderr_does_not_change_the_exit_code() {
    assert_exit_codes_without_stderr("full_stderr", || {
        fs::File::options().write(true).open("/dev/full").unwrap().into()
    });
}
