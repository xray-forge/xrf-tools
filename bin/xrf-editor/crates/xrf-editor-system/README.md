# xrf-editor-system

Desktop integration of XRF Editor that belongs to no single editor. `SystemPlugin` serves it as the `system` command
domain, which runs no jobs.

## What it provides

- Paths: describing a path, revealing it in the file manager, the application's data directory and the default tool
  output.
- Storage: measuring the application's files by kind, clearing the renderer's cache, and pruning the caches.
- Diagnostics, as separate commands by lifetime:
  - the build, fixed at compile time;
  - the host, fixed while the application runs;
  - current usage of the application, its child processes and the machine;
  - memory per process, cheap enough to poll from a status bar. It is read on Windows only, with GPU figures from the
    renderer;
  - the environment variables the application reads.
- Window: showing the window once its page has drawn, approving a close the page agreed to, and logging the page's
  decisions about leaving.
- Webview log: `get_ui_log_level` returns the most verbose level any record is written at, so the page sends nothing
  below it. `write_ui_log` takes at most 512 records, refuses a larger batch whole, and filters each record again before
  writing it to this run's UI log (`xrf_editor_core::logging::UiLog`).

## In the application

`SystemPlugin` manages `MachineProbeState` and `WebviewProcessProbe` itself. The application calls `StartupLog::write`
before any plugin is set up, and manages the `UiLog` its logger opened, which the log commands use.

## Checks

Run `cargo test -p xrf-editor-system` from the repository root.
