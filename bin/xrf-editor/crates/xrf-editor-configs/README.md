# xrf-editor-configs

LTX configuration projects in XRF Editor. The page opens a project as a session over the roots it reads, then browses
its configs, resolved sections, schemas and findings; a directory is formatted or verified as a job. Reading,
resolution and checks come from `xrf-ltx`, `xrf-dltx` and `xrf-ltx-inspect`.

`ConfigsPlugin` manages `ConfigsProjects`, the open projects, and answers the `configs` domain.

- An open project is read again on the pool after a commit changes a config it read.
- A project keeps one resolved root at a time, with its section index and findings; asking for another entry point
  replaces it.
- A declaration search returns at most `ConfigsDeclarationSearch::MAXIMUM_DECLARATIONS` statements and the full count.
- A format commits every rewrite as one change, or none.

The jobs are `configs.verify`, `configs.format` and `configs.check-format`. A format and a format check never run at the
same time.

## Checks

Run `cargo test -p xrf-editor-configs` from the repository root.
