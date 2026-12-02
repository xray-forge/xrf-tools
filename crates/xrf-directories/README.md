# xrf-directories

Resolves where a native application keeps its own files: `appdata` beside the executable when that directory is
writable, as in a portable install, otherwise the system's local data directory. The desktop app and the game both
use it.

## Use

- `DataDirectories::for_identifier(identifier)` takes the local data directory from the bundle identifier
  (`com.xrf.tools`, `com.xrf.game`), so folders are known before anything else runs. `new(local_data)` sets it
  directly.
- `get_app_data_directories()` lists candidate data directories, best first. `get_logs_directories()` lists the `logs`
  folder in each; applications sharing an `appdata` share it.
- `get_writable_executable_directory()` checks once per run whether the executable's directory is writable, by writing
  and removing a probe file, so every caller gets the same answer.

Each application decides what it stores in these folders.

## Checks

Run `cargo test --locked -p xrf-directories` from the repository root.
