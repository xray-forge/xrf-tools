# xrf-cli-translation

The `translation` commands of `xrf-cli`, over translation files: `build`, `format`, `initialize`, `parse`, `verify`. The
format work is `xrf-translation`'s; this crate owns what only the CLI does with them: each command's arguments, its
sweeps, checks and fixes, what it tells a person, and the typed result it deposits for `--json` or `--report`.

## Layout

- `translation_group.rs`: `TranslationGroup`, the domain as the binary registers it.
- One folder per command (`build/`, `format/`, `initialize/`, `parse/`, `verify/`), holding `command.rs`, its
  `report.rs` and the report's nested shapes.

## Checks

Run `cargo test -p xrf-cli-translation` from the repository root.
