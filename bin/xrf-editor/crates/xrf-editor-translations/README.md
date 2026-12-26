# xrf-editor-translations

Translation projects in XRF Editor. The page opens a project as a session and saves edits into it; a project is
verified, formatted, built and imported as jobs. Formats and passes come from `xrf-translation`.

`TranslationsPlugin` manages `TranslationProjects`, the open projects, and answers the `translations` domain.

- An open project is read again after a commit, its own save included, changes a file it read.
- A save writes every edited file or none. It is refused when a file it writes changed since the project was read
  (`TranslationSavePlan`).
- A format is refused while an open project overlaps the directory (`TranslationFormatGuard`), since a later save would
  write the editor's old content back.

The jobs are `translations.verify`, `translations.format`, `translations.check-format`, `translations.build` and
`translations.parse`, which imports one language's XML string tables into JSON sources.

## Checks

Run `cargo test -p xrf-editor-translations` from the repository root.
