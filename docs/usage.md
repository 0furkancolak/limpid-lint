# Limpid Lint: usage

[Main page](../README.md) | [Türkçe](usage.tr.md)

## Rules

| Rule | What it finds | What `max` counts | Default |
|---|---|---|---|
| `positional-bool` | Nameless `true`/`false` arguments such as `render(page, true)` | Nameless values allowed in one call | 0 |
| `magic-index` | Unexplained numbers such as `row.2`, `fields[4]` and `&bytes[4..8]` | Largest index that may be used without a name | 0 |
| `large-test-module` | Large `#[cfg(test)] mod ... { }` blocks in the middle of the code | Lines of the module | 50 |
| `long-method-chain` | Long method chains | Method calls in the chain | 6 |
| `long-closure-chain` | Long chains of calls that take closures | Calls in the chain that take a closure | 3 |
| `unused-allow` | Silencing comments that silence no finding | Rule names without effect allowed in one comment | 0 |

The following rules run only when the settings file names them (the line `[rules.long-condition]` is enough). They were added to the tool later and are off by default, so that an update does not suddenly stop a project that used to pass. The settings file written by `limpid-lint init` turns all of them on.

| Rule | What it finds | What `max` counts | Default |
|---|---|---|---|
| `long-match-arm` | Long `match` arms | Lines in the arm | 20 |
| `long-condition` | Conditions with many parts | `&&` and `\|\|` in one condition | 3 |
| `negated-name` | `bool` values with negated names such as `is_not_ready` and `no_cache` | Negative words in the name | 0 |
| `short-name` | Names of one letter that are used for a long stretch | Lines from the definition of the name to its last use | 15 |
| `large-tuple-return` | Functions that return large nameless tuples such as `-> (u32, u32, u32, u32)` | Values in the tuple | 3 |
| `commented-out-code` | Code that was turned into a comment | Lines of code in one comment | 0 |

A finding is printed when the number is above `max`.

## Running it

You can run the tool inside a project. Without a path it checks the current directory:

```console
$ limpid-lint
src/lib.rs:3:44: magic-index: tuple field `.2` has no name; destructure it or use a struct
src/lib.rs:6:31: positional-bool: `draw` gets a bare true/false; pass an enum variant or a named constant instead
src/lib.rs:7:35: long-method-chain: 8 method calls in one chain; name an intermediate result or extract a function
src/lib.rs:9:1: large-test-module: test module `tests` takes 82 lines here; move it to its own file
1 files checked, 4 findings, 0 errors
```

This short form is used when the output goes to a file or another program. On a terminal the line of code and a marker are shown too:

```console
error[magic-index]: tuple field `.2` has no name; destructure it or use a struct
 --> src/lib.rs:3:48
  |
3 | pub fn city(row: (u32, u32, u32)) -> u32 { row.2 }
  |                                                ^
```

Findings go to standard output, the summary and errors to standard error.

| Option | What it does |
|---|---|
| `--config FILE` | Uses this file instead of the nearest `limpid-lint.toml` |
| `--changed` | Checks only staged files |
| `--since REF` | Checks only the files that the branch changed |
| `--format FORMAT` | Chooses the output format |
| `--baseline FILE`, `--write-baseline FILE` | Accepts old findings and reports only new ones |
| `--stats` | Counts findings by rule and by file instead of printing each one (the 20 files with the most findings) |
| `--diff`, `--fix` | Shows or removes silencing comments that have no effect |
| `--watch` | Checks again when files change, Ctrl+C stops it |
| `--explain RULE` | Shows the reason, an example and the settings of a rule |
| `--completions SHELL` | Prints a completion script for bash, zsh or fish |
| `--help`, `--version` | Prints the options and rules, or the version |

Options that make no sense together are an error and not silently ignored.

| Exit code | Meaning |
|---|---|
| 0 | Clean, or only findings of level `warn` |
| 1 | At least one finding of level `error`, or something to correct with `--diff` |
| 2 | Something could not be checked: a broken file, broken settings, a path that does not exist |

If one file cannot be read, the others are still checked.

### Output formats

- `--format text`: one line per finding. The default outside of a terminal.
- `--format pretty`: shows the line of code and a marker. The default on a terminal. Colours are used only on a terminal and can be turned off with the environment variable `NO_COLOR`.
- `--format json`: a single JSON document with the fields `files_checked`, `findings` (`file`, `line`, `column`, `rule`, `level`, `message`) and `errors` (`file`, `message`). If the settings file is broken, no document is written. The error goes to standard error and the exit code is 2.
- `--format github`: annotations for GitHub Actions. Findings of level `error` become `::warning`, those of level `warn` become `::notice`, and `::error` is for files that could not be checked. Run the tool in the root of the repository so that the paths match. GitHub limits the number of annotations shown for one step.
- `--format sarif`: a SARIF 2.1.0 document, which code scanning services read.

### Checking before a commit

`limpid-lint --changed` checks only the staged `.rs` files, with their staged content. Changes in the working directory that are not staged yet do not affect the result. The file `.git/hooks/pre-commit` can look like this:

```sh
#!/bin/sh
exec limpid-lint --changed
```

This option uses the `git` command and looks at the repository of the current directory. The settings file is read from the disk and not from the staged files.

### Checking the changes of a branch

`limpid-lint --since origin/main` checks the files that changed since the current branch left `origin/main`. Later changes on the other branch do not count. The content is read from the disk, so changes that are not committed are included. New files that were never added to git are not. In CI the history of the repository is needed too (`fetch-depth: 0` for `actions/checkout`). Without it the common commit cannot be found and the tool fails.

### Starting in an existing project

To stop only new findings without correcting the old ones, you can create a list:

```sh
limpid-lint --write-baseline limpid-baseline.json
limpid-lint --baseline limpid-baseline.json
```

Findings on the list are not printed and do not affect the exit code. The summary says how many there are. A finding is recognised by its file, its rule and the text of its line, not by the line number. Code added above does not make it new, but it is reported again when the line itself changes. File names are written relative to the folder of the list. `--write-baseline` writes the list from scratch, so it has to run on the whole project.

### Automatic correction

`--fix` corrects only `unused-allow` findings: it deletes a comment that silences nothing, and removes only the unneeded names from a comment that is partly needed. Other findings need a name or a decision and are not corrected automatically. Before a file is written, its tokens are compared to verify that the code has not changed. The remaining findings are then printed. `--diff` shows the same changes, without touching the files, as a patch for `git apply`.

### Shell completion

```sh
# bash: in ~/.bashrc
eval "$(limpid-lint --completions bash)"
# zsh: in ~/.zshrc, after the compinit line
source <(limpid-lint --completions zsh)
# fish
limpid-lint --completions fish > ~/.config/fish/completions/limpid-lint.fish
```

### The settings file

`limpid-lint init` writes a `limpid-lint.toml` with all rules and their explanations to the current directory. It does not change an existing file. A directory named `init` can be checked by writing `./init`.

For every path that is checked, the tool uses the `limpid-lint.toml` in that directory, or else the nearest one in the directories above. In this way `limpid-lint /other/project` works with the settings of that project. The file in use is named on standard error in a `settings: ...` line. With `--config FILE`, only that file counts for all paths. Settings files of projects below the checked directory are not read. Settings that are not written have their default value, and unknown names are an error.

```toml
exclude = ["generated/", "/src/bindings.rs"]
respect-gitignore = true

[rules.magic-index]
max = 1
include-tests = true

[rules.long-method-chain]
allowed-starts = ["Command::new", "builder", "Query::select"]

[rules.long-closure-chain]
enabled = false

[rules.long-condition]
level = "warn"

[[overrides]]
paths = ["examples/", "benches/"]
rules.magic-index.enabled = false
rules.positional-bool = { level = "warn", max = 1 }
```

`level` sets how serious a rule is. The default is `"error"`. With `"warn"` the findings are still shown but do not affect the exit code.

`[[overrides]]` gives some files different settings. The patterns in `paths` are written like those in `exclude`. Only the values you write change, the others come from the general settings. If several sections match a file, the later one counts.

The patterns in `exclude` are written like lines of `.gitignore` and start from the directory of the settings file, or from the current directory for a file given with `--config`. An excluded file is not checked even if it is named on the command line, because commit tools pass file names one by one.

In a Git repository, files ignored by `.gitignore` are not checked. If the file system does not tell upper and lower case apart (the default on macOS), the `.gitignore` patterns do not either, as in git. The patterns in `exclude` and `paths` always do. `respect-gitignore = false` turns the ignoring off. A file that you name directly is checked even if it is in `.gitignore`.

`allowed-starts` applies only to `long-method-chain`: chains that start with one of these calls are not reported. The last parts of the name are enough. `Command::new` also matches `std::process::Command::new(..)`. The default list is `["Command::new", "builder"]`, and a list that you write replaces it.

`include-tests` decides whether a rule also runs in test code. The default is `false` for `magic-index` and `true` for the other rules, because tests often access small, known data with something like `lines[1]`. For `large-test-module`, `false` is the same as turning the rule off. This counts as test code:

- Modules, functions and `impl` blocks with `#[cfg(test)]` or `#[cfg(all(test, ...))]`, and files that start with `#![cfg(test)]`
- The file `checks.rs` that belongs to `#[cfg(test)] mod checks;` and the modules below it, also if `#[path = "..."]` gives the file another name
- Functions with `#[test]`, `#[tokio::test]`, `#[rstest]`, `#[fixture]`, `#[test_case]`, `#[test_matrix]`, `#[quickcheck]`, `#[wasm_bindgen_test]` or `#[bench]`, judged by the last part of the attribute's name
- Files in the `tests` directories of a package, and files named `tests.rs` or `test.rs`

### Silencing one place

```rust
// limpid-lint: allow(magic-index) the protocol fixes the order of the fields
fn parse_header(bytes: &[u8]) -> u8 {
    bytes[4]
}

draw(3, true); // limpid-lint: allow(positional-bool)
```

- A comment on its own line covers the item, expression, `match` arm or field value that starts right below it. If the item has attributes (`#[...]`), the comment has to stand above them. This also works for macro arguments separated by commas.
- A comment behind code covers only that line. A comment at the end of a `vec![` line does not cover the arguments below. The line of a finding is the one where the expression starts.
- Several rules can be separated by commas. A misspelled rule name is an error and does not go unnoticed.
- A comment that silences nothing is reported as `unused-allow`. If a comment is needed only on some platforms, `unused-allow` can be added to its list. Comments for a rule that is turned off are not judged.

## Comparison with Clippy

The comparison was made with Clippy 0.1.97. The list of lints and their descriptions were read, and a sample file with the patterns above was tried with the groups `all`, `pedantic`, `nursery` and `restriction` turned on.

| Topic | What Clippy has | In this tool |
|---|---|---|
| Long function | `too_many_lines` | None, Clippy is enough |
| Complex function | `cognitive_complexity` | None, Clippy is enough |
| Deeply nested blocks | `excessive_nesting`. It was seen to work when `clippy.toml` sets `excessive-nesting-threshold` | None, Clippy is enough |
| Complex type | `type_complexity` | None, Clippy is enough |
| Many `bool` in a definition | `fn_params_excessive_bools`, `struct_excessive_bools` | None, Clippy is enough |
| Nameless `true`/`false` in a call | No counterpart found. The lint above looks at the definition and by default wants more than three `bool`. It does not report the call `draw(3, true)` of a function with one `bool` | `positional-bool` |
| `row.2` on a tuple | No counterpart found | `magic-index` |
| `fields[4]` on a slice | `indexing_slicing` looks at the risk of a panic: it also warns about `fields[CITY]`, and does not warn about a valid index into an array of fixed size | `magic-index` looks only at nameless numbers |
| `x.get(0)` | `get_first` | None, Clippy is enough |
| Test module between code | `items_after_test_module` looks only at its place, `tests_outside_test_module` at whether the module exists. `inline_modules` reports all inline modules whatever their size | `large-test-module` uses a limit of lines and looks only at test modules |
| Long chain | No counterpart found | `long-method-chain`, `long-closure-chain` |
| Long `match` arm | No counterpart found. `too_many_lines` looks at the whole function | `long-match-arm` |
| Long condition | No counterpart found. `nonminimal_bool` reports only expressions that can be simplified | `long-condition` |
| Negated `bool` name | No counterpart found | `negated-name` |
| Short name | `many_single_char_names` (pedantic) counts names in the same scope, `min_ident_chars` (restriction) does not consider how long a name is used | `short-name` looks at the distance between the definition and the last use |
| Large tuple as return type | `type_complexity` did not report a tuple of five values `(u32, ..)` in the trial | `large-tuple-return` |
| Commented-out code | No counterpart found | `commented-out-code` |

There is a partial overlap with `inline_modules`. Its documentation says that it skips `#[cfg(test)]` modules, but in the trial with `cargo clippy --all-targets` it reported the test module too. In a project that wants no inline modules at all, that lint may be enough. This rule exists to allow short test modules.

## How it works

1. `discover` finds the `.rs` files in the given paths. It skips hidden directories, the `target` directory next to a `Cargo.toml`, symbolic links, the `._name.rs` metadata files that macOS creates on some disks, and files that are excluded or ignored by git. With `--changed` the list of files and their content come from `git`, with `--since` only the list. `project` finds the settings file for each path and applies the settings for single files.
2. `source` reads a file and turns it into a syntax tree with `syn`. Files over 1 MiB or not in UTF-8 are errors. `nesting` refuses extremely nested code before it is parsed, because `syn` would overflow the stack and crash the program on such a file.
3. Each rule under `rules` walks the tree in its own module. The inside of macros such as `println!` is checked if it consists of expressions separated by commas.
4. `comments` finds the comments and `silence` the silencing in them. Comments are not part of the tree, so they are searched in the text between two tokens. The inside of string literals is not mistaken for a comment.
5. `test_code` and `test_files` find where test code is, and `checker` drops findings that are out of scope or silenced. `baseline` removes known findings, `report` prints the rest in the order of the lines, and `app` decides the exit code.
6. `fix` calculates the corrected lines, `diff` shows them, and `replace_file` replaces the file in a single step. `watch` compares the size and time of change of the files twice a second.

Some uses are not reported, on purpose, to avoid false alarms:

- `positional-bool`: methods with one argument (`options.append(true)`), constructors with one value such as `Some(true)`, calls with one argument to `new`, `from`, `drop`, `black_box`, `set_...` and `with_...`, and names such as `store`, `insert`, `map_or` and `replace` that take a `bool` as data.
- `magic-index`: `.0` and `[0]`.
- `negated-name` and `large-tuple-return`: functions in the implementation of a trait, because the trait decides the signature.
- `commented-out-code`: doc comments, `/* */` comments and comments that contain three backticks.
- `long-method-chain`: the same method several times in a row (`command.arg(..).arg(..)`) counts once.

`cargo test` runs the tests. One of them runs the tool on its own source code and expects a clean result.

## Limits

- The tool looks only at the syntax and knows no types. The exceptions above work by name: your own method `insert(key, true)` is not reported either, while something like `map[..]` on a `HashMap<u32, _>` can be mistaken for a slice.
- `positional-bool` does not report a method with one argument such as `parse(true)`, nor the call `Window::new(true)`.
- `magic-index` does not look at `.get(4)` and `.nth(4)`. Because `max` is at least 0, no setting reports `.0` and `[0]`.
- The inside of `macro_rules!` definitions and of macros with their own syntax is not checked. A silencing comment inside such a macro covers only the first line below it. In `matches!`, only the first argument is looked at.
- `long-method-chain` recognises constructor chains by name and not by type: without type information, `Command::new(..)` and `Regex::new(..)` look the same. This is why the exceptions are in the `allowed-starts` list, and a chain that starts with a call on the list is not reported whatever is added to its end.
- The declaration `#[path = "..."] mod x;` is looked up in the directory of the file and one directory above. A test file linked from farther away is not recognised. Files linked from inside an inline module are not recognised as tests either, nor is the inside of macros such as `proptest!`.
- `large-test-module` recognises only `#[cfg(test)]` and `#[cfg(all(test, ...))]` modules.
- Fragments for `include!` that are not valid Rust files on their own, cargo-script files with a `---` section at the start, and syntax that is valid only in the 2015 edition cannot be parsed. These files are reported as errors and the exit code is 2.
- The limit for nesting is estimated from the number of tokens: a file is refused if a single expression has more than 5,000 tokens, for example one chain with thousands of links. Long `match` blocks and lists are not affected.
- Silencing works only with `//` comments.
- `--fix` corrects nothing except silencing comments. If the explanation of a comment goes on in a separate comment on the next line, that line stays.
- `commented-out-code` checks whether a comment can be parsed as Rust. An explanation that looks much like code can be reported by mistake, and unfinished code can be missed. `negated-name` looks for English words.
- `--watch` checks all files again after every change and keeps no results. In a trial with about 880 files, a full check took around 6 seconds on Linux.
- `--watch` does not notice a change that leaves the size and the time of change as they were.
- A `--baseline` list is applied only to files in the given paths. Old entries of deleted files stay on the list and are not mentioned.
- The SARIF output was validated against the official schema, but it was not tried by uploading it to GitHub code scanning.
- The completion scripts were tried on Linux with bash 5.2, zsh and fish, and on macOS with the bash 3.2 and zsh 5.9 of the system. fish was not tried on macOS.
- `--changed` and `--since` do not accept a path in another repository. `--since` does not see files that were not added to git. A path that is not on the disk is no error if it is in the index of git or in the compared changes (for example as deleted). Otherwise the exit code is 2.
- The GitHub annotations were not tried in a real Actions run. Only the text that is written was tested.
- If a build directory other than `target` is used and is not in `.gitignore`, the `.rs` files in it are checked too.
- File names are compared byte by byte. On macOS, letters such as `ç`, `ş` and `ü` can be stored in a file name in two parts (NFD). Such a name does not match the one-part spelling (NFC) in `exclude`, `paths` and `.gitignore`, and its old findings look new when `--since` and `--baseline` are used together. These files are still checked.
- `--fix` replaces the file with a new one. Permissions are kept, extra attributes such as Finder tags are not.
- The tool was tried on Linux and on macOS 27.3 (Apple M4), built from source. On macOS the tests, all output formats, `--changed`, `--since`, `--baseline`, `--diff`, `--fix`, `--watch` and a check on an exFAT disk were run. `cargo install` was tried into a temporary directory. The speed was not measured separately. The Intel half of the Mac package was only started with Rosetta, never used on a real Intel Mac.
- On Windows the tests run on a Windows Server 2022 machine of GitHub, and nobody has used the tool there by hand. Reports show paths with `\`, while the `--baseline` file, SARIF output and the `--diff` patch use `/` on every system. There is no completion script for PowerShell.
