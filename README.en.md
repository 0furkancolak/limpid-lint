<p align="center"><img src="assets/logo/logo.svg" width="128" alt="limpid-lint logo"></p>

# limpid-lint

[Türkçe](README.md) (the full documentation)

A small command-line tool that finds hard-to-read Rust patterns. It parses the code with `syn` and prints the file, the line, the rule and a short suggestion for each finding. It does not repeat what Clippy already checks.

| Rule | Finds |
|---|---|
| `positional-bool` | Bare `true`/`false` arguments, such as `render(page, true)` |
| `magic-index` | Unexplained numbers, such as `row.2` or `fields[4]` |
| `large-test-module` | Large inline `#[cfg(test)]` modules |
| `long-method-chain`, `long-closure-chain` | Long chains of method calls or closures |
| `unused-allow` | Silencing comments that silence nothing |
| `long-match-arm`, `long-condition`, `negated-name`, `short-name`, `large-tuple-return`, `commented-out-code` | Run only when the settings file names them |

`limpid-lint --explain magic-index` shows why a rule exists, an example and its settings.

## Installation

Once a version is published, you can download a package for macOS (Apple Silicon) or Linux (x86-64) from the [Releases](https://github.com/0furkancolak/limpid-lint/releases) page, unpack it and put `limpid-lint` into a directory in your `PATH`. The macOS program is not signed with an Apple certificate yet, so macOS blocks a downloaded copy until you allow it:

```sh
xattr -d com.apple.quarantine limpid-lint
```

To build it from source you need a stable Rust toolchain. In a copy of this repository:

```sh
cargo install --path . --locked
```

## Examples

```sh
limpid-lint                          # check the current directory
limpid-lint init                     # write a limpid-lint.toml with every rule
limpid-lint --changed                # only files staged in git, for a pre-commit hook
limpid-lint --since origin/main      # only files changed on this branch
limpid-lint --format sarif           # also: text, json, github, pretty
limpid-lint --write-baseline known.json
limpid-lint --baseline known.json    # report only new findings
limpid-lint --diff                   # show what --fix would change
```

```console
$ limpid-lint
src/lib.rs:1:48: magic-index: tuple field `.2` has no name; destructure it or use a struct
1 files checked, 1 findings, 0 errors
```

The exit code is 0 when everything is clean, 1 when something was found and 2 when something could not be checked. A single place can be silenced with a comment:

```rust
draw(3, true); // limpid-lint: allow(positional-bool)
```

## Limits

- Only the syntax is checked; the tool does not know types. Exceptions work by name, so some findings will be wrong and some problems will be missed.
- Macro definitions and macros with their own syntax are not checked.
- `--fix` only removes silencing comments without effect.
- File names are compared byte by byte. A name with decomposed accents (NFD), as macOS can store it, does not match the composed (NFC) spelling in `exclude`, `paths` or `.gitignore`, and its known findings look new when `--since` and `--baseline` are combined.
- The tool was tested on Linux and, built from source, on macOS 27.3 (Apple M4): the tests, every output format, `--changed`, `--since`, `--baseline`, `--diff`, `--fix`, `--watch`, a scan on an exFAT disk, `cargo install` into a temporary directory, and completions in bash 3.2 and zsh 5.9. Not tried on macOS: a downloaded signed package and fish completions. The speed was not measured there.

The Turkish README has the full list, all settings and the comparison with Clippy.

## License

[MIT](LICENSE). The licenses of the libraries in the program are in [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt).
