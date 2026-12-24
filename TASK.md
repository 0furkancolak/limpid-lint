# limpid-lint

Okunaksız Rust kalıplarını bulur.

## Requirements

- A command-line checker built on `syn` that reports file, line, rule name and a short suggestion, with a non-zero exit code when something is found.
- First compare with existing Clippy lints (for example `too_many_lines`, `fn_params_excessive_bools`, `cognitive_complexity`). Do not reimplement what Clippy already covers; write that comparison in the README.
- Rules to start with: positional `true`/`false` arguments at call sites, unexplained numeric tuple or slice indices, large inline test modules that belong in their own file, long closure or method chains.
- Each rule can be switched off or given a threshold in a TOML file, and silenced for one item with a comment.
- Every rule has tests for code it must report and code it must leave alone.
- Run it on its own source; the result must be clean.
- Files can be left out with `exclude` patterns in the TOML file, and files ignored by git are skipped unless that is switched off.
- Besides text, the report can be written as JSON and as GitHub Actions annotations (`--format`).
- Silencing comments that silence nothing are reported (`unused-allow`).
- Test code is recognised through common test attributes (`#[rstest]`, `#[tokio::test]` and similar) and through `#[cfg(test)] mod x;` in the parent file.
- `--changed` checks only the files staged in git, with their staged content, so it works as a pre-commit hook.
- `long-method-chain` has a configurable list of allowed chain starts for builders, and `--explain <rule>` describes a rule.

## Done

Every check in `CLAUDE.md` passes, the program was run and its output seen, the README is complete, and a pull request to `main` is open with its CI green.
