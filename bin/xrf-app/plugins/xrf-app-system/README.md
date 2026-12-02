# xrf-app-system

Desktop integration in the XRF desktop application that belongs to no editor: filesystem paths and default tool output,
this instance and its machine cost, closing the window, and the webview's log.

## Layout

- `paths`: what a path currently holds, revealing one in the file manager, the application's data root, and where
  tools write when no destination is named.
- `diagnostics`: separate readings by lifetime:
  - the build, fixed at compile time;
  - the host (`HostInfo`), fixed while the application runs;
  - current usage (`RuntimeSnapshot`, with `DescendantUsage` for child processes);
  - per-process memory (`memory`), cheap enough to poll from a status bar; webview processes are read on Windows only,
    and GPU figures come from the renderer;
  - the set environment variables, and `StartupLog`, the log's first lines.
- `window`: approving a close the page asked about first, and what the page decided about leaving.
- `ui_log`: the webview's log. `get_ui_log_level` returns the most verbose level any record is written at, so the page
  sends nothing below it; `write_ui_log` takes a batch of at most 512 records, refusing a larger one whole, filters
  each again and writes it to this run's UI log file (`xrf_app_core::logging::UiLog`).
- `plugin` and `ipc`: `SystemPlugin` and its command domain.

## In the application

`SystemPlugin` manages `MachineProbeState` and `WebviewProcessProbe`. The application writes `StartupLog` as it starts,
before any plugin is set up, and manages the `UiLog` its logger opened, which the `ui_log` commands take. The `system`
domain runs no jobs.

## Checks

Run `cargo test -p xrf-app-system` from the repository root.
