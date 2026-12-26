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

**macOS and Linux**, with [Homebrew](https://brew.sh). The Mac package runs on Apple Silicon and Intel:

```sh
brew install 0furkancolak/tap/limpid-lint
```

**Windows**, with [Scoop](https://scoop.sh):

```powershell
scoop bucket add 0furkancolak https://github.com/0furkancolak/scoop-bucket
scoop install limpid-lint
```

Installers are on [the page of the latest release](https://github.com/0furkancolak/limpid-lint/releases/latest): `-setup.exe` for Windows, `.deb` for Debian and Ubuntu. The Windows file is not signed, so Windows warns when it is opened.

You can also download a package for macOS (Apple Silicon and Intel), Linux (x86-64) or Windows (x86-64) from the [Releases](https://github.com/0furkancolak/limpid-lint/releases) page, unpack it and put `limpid-lint` into a directory in your `PATH`. The Mac package is signed and approved by Apple. The Windows package is not signed, so Windows warns when a copy downloaded by hand is opened.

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
- The tool was tested on Linux and, built from source, on macOS 27.3 (Apple M4): the tests, every output format, `--changed`, `--since`, `--baseline`, `--diff`, `--fix`, `--watch`, a scan on an exFAT disk, `cargo install` into a temporary directory, and completions in bash 3.2 and zsh 5.9. Not tried on macOS: fish completions. The speed was not measured there. The Intel half of the Mac package was tried with Rosetta, not on a real Intel Mac.
- On Windows the tests run on a Windows Server 2022 machine of GitHub, but nobody has used the tool there by hand. Reports show paths with `\`, while the `--baseline` file, SARIF and the `--diff` patch use `/` on every system. There is no completion script for PowerShell.

The Turkish README has the full list, all settings and the comparison with Clippy.

## License

[Apache-2.0](LICENSE). The licenses of the libraries in the program are in [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt).
