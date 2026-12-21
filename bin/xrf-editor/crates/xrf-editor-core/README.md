# xrf-editor-core

Infrastructure every plugin of XRF Editor builds on: mounted asset roots and their changes, documents
opened as sessions in owner scopes, the worker pool and jobs, the loopback transport, the application's directories,
its log, and the windows plugins draw into. Every plugin crate depends on it; it depends on none of them.

## Layout

- `assets`: the mounted asset roots (`AssetMountState`) every domain reads through, and the changes a commit fans out
  to subscribers.
- `session`: documents opened as sessions: `opening` (a slot publishing snapshots), `handles` (a domain's openings,
  `Sessions`), `scopes` (the owner scopes releasing them, `SessionScopes`), `parts` (values read apart from a session)
  and `changes` (what a commit moves them by).
- `content`: `ContentStore`, the bulk content open documents' steps reach, held once by key under one budget for the
  application; a document holds it through a `ContentHold` that lets go what its steps no longer reach.
- `execution`: `ExecutionState`, how much of the machine the application may use and the one pool it uses.
- `jobs`: `JobRegistry`, identity, exclusion and cancellation for work outliving one command response.
- `transport`: the loopback HTTP server bulk bytes cross, so a large answer never blocks the window's thread.
- `directories`: `EditorDirectories`, the application's data, preferences, caches and default tool output, built on
  [xrf-directories](../../../../crates/xrf-directories/README.md).
- `logging`: `EditorLogSetup` installs the `xrf-editor` log through
  [xrf-logging](../../../../crates/xrf-logging/README.md), to the console and the run's log file, panics included. `UiLog` writes the webview's records, filtered by the same
  `RUST_LOG` and stamped with the webview's time, to the run's UI log beside it. The last ten runs are kept.
- `window`: the window a command came from, native window handles, and the windows approved to close.
- `ipc`: the macro every plugin crate expands its command domains through, and core's own domains.
- `plugins`: core's plugins, `AssetsPlugin`, `JobsPlugin`, `SessionsPlugin` and `TransportPlugin`.

A plugin crate declares its command domains once, in `ipc/domains.rs`: each wire name beside its Rust command path, its
bulk routes and its job kinds. `define_runtime_domains` expands that into a module per domain with its plugin builder,
dispatch handler, routes and job kinds; the application's build script reads the same file to declare the inline
plugins and their permissions.

## In the application

The application installs the log first (`EditorLogSetup::install`), so nothing before Tauri runs is lost, then manages
core's state before any plugin sets up: `ExecutionState`, `AssetMountState`, `ContentStore`, `SessionScopes`, `EditorDirectories`, the
`UiLog`, `WindowHandles`, `WindowCloseApprovals` and the `JobRegistry`. Core's plugins answer four domains:

- `assets`: probing and listing roots, engine detection, text commits and change subscriptions, with the bulk routes
  `read_asset` and `read_texture`.
- `jobs`: list, attach and cancel.
- `sessions`: binding openings to scopes and releasing them.
- `transport`: the endpoint the bulk routes are served at.

The `typescript-bindings` feature derives the Specta types and command bindings. The `fixtures` feature gives plugin
crates' tests helpers for opening sessions and reading what a session read.

## Checks

Run `cargo test -p xrf-editor-core` from the repository root.
