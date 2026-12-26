<div align="center">

<img src="assets/logo/logo.svg" width="112" alt="">

<h1>Limpid Lint</h1>

Finds Rust code that is hard to read and prints a short suggestion for each place. It works beside Clippy and does not repeat it.

[Website](https://limpid-lint.nafru.com/en/) | [Download](https://github.com/0furkancolak/limpid-lint/releases/latest) | [Sponsor](https://github.com/sponsors/nafrucom)

English | [Türkçe](README.tr.md) | [Deutsch](README.de.md)

[![Release](https://img.shields.io/github/v/release/0furkancolak/limpid-lint)](https://github.com/0furkancolak/limpid-lint/releases/latest)
[![CI](https://github.com/0furkancolak/limpid-lint/actions/workflows/ci.yml/badge.svg)](https://github.com/0furkancolak/limpid-lint/actions/workflows/ci.yml)
[![Licence](https://img.shields.io/badge/Licence-Apache--2.0-blue)](LICENSE)

</div>

![Limpid Lint reports a nameless tuple field, a bare true argument and a chain of nine method calls, each with the line of code and a suggestion](docs/ekran.png)

## Why

The code compiles and Clippy is quiet, but nobody who reads `render(page, true, 3)` knows what `true` means without opening the function. What is `row.2`? What happens in the middle of a chain of eight calls? The same comments are written again in every review, because the usual tools do not look for these things.

Limpid Lint looks for exactly these patterns and says what could stand there instead. That leaves the reviewer time for the logic.

## Features

These rules always run. A finding is printed when the number goes over the limit, which you can change:

| Rule | What it finds | Limit |
| --- | --- | --- |
| `positional-bool` | Bare `true` and `false` arguments, such as `render(page, true)` | 0 |
| `magic-index` | Unexplained numbers, such as `row.2`, `fields[4]` and `&bytes[4..8]` | 0 |
| `large-test-module` | Large `#[cfg(test)]` modules in the middle of the code | 50 lines |
| `long-method-chain` | Long chains of method calls | 6 calls |
| `long-closure-chain` | Long chains of calls that take closures | 3 calls |
| `unused-allow` | Silencing comments that silence nothing | 0 |

- **Six more rules on request.** Long `match` arms and conditions, negated and very short names, large tuples as return types, and commented-out code.
- **Only what you changed.** `--changed` checks staged files, and `--since origin/main` checks the files of your branch.
- **A quiet start in old projects.** A baseline hides today's findings, so only new ones are reported.
- **Settings for each path.** `limpid-lint.toml` sets limits, `warn` or `error`, excluded files and exceptions for some folders.
- **Every rule explains itself.** `--explain` gives the reason, an example and the settings.
- **Output for CI.** JSON, SARIF and GitHub Actions annotations.

## Install

**macOS and Linux**, with [Homebrew](https://brew.sh):

```sh
brew install 0furkancolak/tap/limpid-lint
```

**Windows**, with [Scoop](https://scoop.sh):

```powershell
scoop bucket add 0furkancolak https://github.com/0furkancolak/scoop-bucket
scoop install limpid-lint
```

**Installers and archives** are on [the page of the latest release](https://github.com/0furkancolak/limpid-lint/releases/latest):

| System | File |
| --- | --- |
| Windows (x86_64) | `-setup.exe`, installs for your user and adds the program to `PATH`, or `.zip` |
| Debian and Ubuntu (x86_64) | `.deb` |
| Other Linux (x86_64) | `.tar.gz` |
| macOS (Apple Silicon and Intel) | `.zip` |

The Mac package is signed and notarized by Apple. The Windows files are not signed, so Windows warns when you open a copy you downloaded by hand. You can check a download against the `SHA256SUMS` file on the same page. The git options need `git`.

**From source**, with a stable Rust:

```sh
git clone https://github.com/0furkancolak/limpid-lint
cd limpid-lint
cargo install --locked --path .
```

## Quick start

```sh
limpid-lint                            # check the current directory
limpid-lint --changed                  # check only the files staged in git
limpid-lint --since origin/main        # check the files changed on your branch
limpid-lint --explain magic-index      # why a rule exists, with an example
limpid-lint init                       # write a limpid-lint.toml with every rule and setting
```

The exit code is 0 when the code is clean or has only warnings, 1 for findings, and 2 when something could not be checked.

One comment silences one place:

```rust
draw(3, true); // limpid-lint: allow(positional-bool)
```

To start in an existing project, record today's findings once and check against them from then on:

```sh
limpid-lint --write-baseline limpid-baseline.json
limpid-lint --baseline limpid-baseline.json
```

## Limits

- **It looks only at the syntax and knows no types.** Exceptions work by name, so some findings will be wrong and some problems will be missed.
- Macro definitions, and macros with a syntax of their own, are not checked.
- `--fix` does not rewrite your code. It only removes silencing comments that have no effect.
- `--watch` checks all files again after every change.
- SARIF output was checked against the official schema but never uploaded to GitHub. The annotations were not tried in a real Actions run.
- File names are compared byte by byte, which matters on macOS for names with accents.
- **Nobody has used it by hand on Windows yet.** The tests run there on a Windows Server 2022 machine of GitHub. The Intel half of the Mac package ran with Rosetta, not on a real Intel Mac.

The [full list](docs/usage.md#limits) says what each rule leaves out. The reference also has the [comparison with Clippy](docs/usage.md#comparison-with-clippy).

## Documentation

- [Usage](docs/usage.md): all rules and settings, output formats, silencing, the comparison with Clippy, how it works and the full list of limits.
- [Changelog](CHANGELOG.md)
- [Security policy](SECURITY.md)

## Contributing

Bug reports and ideas are welcome as [issues](https://github.com/0furkancolak/limpid-lint/issues). Before you send a change, please run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked`. Security problems do not belong in a public issue. [SECURITY.md](SECURITY.md) describes how to report them privately.

## Support

Limpid Lint is free. If it helps you, you can support the work through [GitHub Sponsors](https://github.com/sponsors/nafrucom), and every feature stays free either way.

## Licence

[Apache-2.0](LICENSE). The licences of the included libraries are in [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt).

Made by [Nafru](https://nafru.com). For anything else, use the [contact page](https://nafru.com/en/contact).
