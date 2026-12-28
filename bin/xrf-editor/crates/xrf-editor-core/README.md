# xrf-editor-core

Infrastructure shared by every plugin of XRF Editor. Each plugin crate depends on it, and it depends on none of them.

## What it provides

- `AssetMountState` is the mounted asset roots every domain reads and writes through. A commit moves the open sessions
  to the new files, then notifies subscribers and pages.
- `Sessions` holds a domain's open documents, one per handle, as snapshots and parts from
  [xrf-session](../../../../crates/xrf-session/README.md). `SessionScopes` closes them when their tool or window closes.
- `ContentStore` keeps bulk content of open documents once under one budget. A document holds content through a
  `ContentHold`.
- `ExecutionState` is the application's one worker pool.
- `JobRegistry` tracks, excludes and cancels work that outlives one command response.
- `TransportServer` is the loopback HTTP server for bulk bytes, so a large answer never blocks the window's thread.
- `EditorDirectories` locates application data, preferences, caches and default tool output, on top of
  [xrf-directories](../../../../crates/xrf-directories/README.md). `Preferences` keeps the backend's settings between
  runs.
- `EditorLogSetup` installs the `xrf-editor` log through [xrf-logging](../../../../crates/xrf-logging/README.md): the
  console and the run's log file, panics included. `UiLog` writes the webview's records, filtered by the same `RUST_LOG`
  and stamped with the webview's time, to a separate file beside it. The last ten runs are kept.
- `InvokingWindow`, `WindowHandles`, `WindowCloseApprovals` and `WindowReveals` tell a plugin which window sent a
  command, its native handle, whether it may close, and whether it still waits hidden for its page.

## Declare a plugin's commands

A plugin crate declares its command domains once, in `ipc/domains.rs`: each wire name beside its Rust command path, its
bulk routes and its job kinds. `define_runtime_domains` expands the list into a module per domain with its plugin
builder, dispatch handler, routes and job kinds. The application's build script reads the same file to declare the
plugins and their permissions.

## In the application

The application calls `EditorLogSetup::install` first, so nothing logged before Tauri runs is lost. Before any plugin
sets up, it manages `ExecutionState`, `AssetMountState`, `ContentStore`, `SessionScopes`, `EditorDirectories`, `UiLog`,
`WindowHandles`, `WindowCloseApprovals`, `WindowReveals` and an `Arc<JobRegistry>`.

Core's own plugins serve four domains:

- `assets`: probing and listing roots, engine detection, text commits and change subscriptions, with the bulk routes
  `read_asset` and `read_texture`.
- `jobs`: listing, attaching to and cancelling jobs.
- `sessions`: binding sessions to scopes and releasing them.
- `transport`: the address and token of the bulk routes.

## Features

- `typescript-bindings` derives the Specta types and command bindings.
- `fixtures` gives the tests of plugin crates helpers for opening sessions, registering jobs and creating a UI log.

## Checks

Run `cargo test -p xrf-editor-core` from the repository root.
