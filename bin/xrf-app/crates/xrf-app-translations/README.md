# xrf-app-translations

Translation projects in the XRF desktop application: a project opened as a session, one file's edits saved into it,
and a project verified, formatted, built and imported as jobs. Formats and passes are `xrf-translation`; this crate
holds a project open, follows its files and answers the editor.

## Layout

One type to a file, grouped by concern:

- `project/`: the opened project.
  - `TranslationProjects`: the open translations projects, each held by the tool that opened it and read again when a
    commit moves a file it read.
  - `TranslationProjectRead`: reading a project through the shared roots, recording every file and listing it reads.
- `save/`: `TranslationSavePlan` and `TranslationSaveOutcome`, what one save addresses, taken as a single read before
  any filesystem work, and how it ended.
- `format/`: formatting a project.
  - `TranslationsFormatRun`: normalizing the JSON translation sources under a directory, or checking that they are.
  - `TranslationFormatGuard`: keeps a formatting run off files an open editor holds, since a later save would write the
    editor's pre-format buffers back.
- `request/`: the commands' requests, one to a file.
- `commands/`: opening, restoring and closing a project; reporting which layout a set of roots looks like; checking
  that a language can hold a value; saving one file's pending edits; and verifying, formatting, checking the format
  of, building and importing a project.
- `plugin` and `ipc`: `TranslationsPlugin` and its command domain.
- `tests`: saves and formatting runs against an open project.

## In the application

`TranslationsPlugin` manages `TranslationProjects`. An open project is read again when a commit, a save included,
moves a file it read. The `translations` domain runs the jobs `translations.verify`, `translations.format`,
`translations.check-format`, `translations.build` and `translations.parse` (importing one language's XML string tables
into JSON sources).

## Checks

Run `cargo test -p xrf-app-translations` from the repository root.
