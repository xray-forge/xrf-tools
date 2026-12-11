# xrf-cli-translation

The `translation` commands of `xrf-cli`, over translation sources and the XML string tables the game loads. `parse`
turns XML translations into JSON sources, `initialize` gives each id a `null` placeholder for every language it has no
text in, `format` normalizes JSON
sources, `build` writes them into gamedata as string tables, and `verify` checks that sources build to tables the game
loads as written and are translated into every language. Reading, writing and checking translations are
`xrf-translation`'s work; this crate owns the arguments and the reports.

## Layout

- `translation_group.rs`: `TranslationGroup`, the domain as the binary registers it.
- One directory per command (`build/`, `format/`, `initialize/`, `parse/`, `verify/`), each holding `command.rs`;
  `verify/` also holds `report.rs`.

## Checks

Run `cargo test -p xrf-cli-translation` from the repository root.
