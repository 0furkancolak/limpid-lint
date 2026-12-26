# Changelog

## 0.2.0

- The licence is Apache-2.0 instead of MIT
- A setup program for Windows and a `.deb` package for Debian and Ubuntu
- The Mac package also runs on Macs with an Intel processor
- Package for Windows (x86_64)
- Installation with Homebrew and Scoop

## 0.1.0 (not released yet)

The first version.

- Six rules that always run: `positional-bool`, `magic-index`, `large-test-module`, `long-method-chain`, `long-closure-chain` and `unused-allow`.
- Six rules that run when the settings name them: `long-match-arm`, `long-condition`, `negated-name`, `short-name`, `large-tuple-return` and `commented-out-code`.
- Settings in `limpid-lint.toml`: thresholds, `warn` or `error` for each rule, excluded files and different settings for some paths. `limpid-lint init` writes a commented file.
- Silencing comments for a single place: `// limpid-lint: allow(rule-name)`.
- `--changed`, `--since` and `--baseline` limit the report to staged files, to the files of a branch or to new findings.
- Reports for people at a terminal and as text, JSON, SARIF or GitHub Actions annotations, and `--stats` for numbers.
- `--fix` and `--diff` for silencing comments without effect, `--watch`, `--explain`, and completions for bash, zsh and fish.
