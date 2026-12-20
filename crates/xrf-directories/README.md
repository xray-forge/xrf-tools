# xrf-directories

Resolves where a native application finds and keeps its files. An install is laid out as an X-Ray game install: the
executables at its root, native libraries flat in `bin/`, written files in `appdata/`, licence notices in `licenses/`
and derived data packaged ahead of play in `derived-data/`. Written files go to `appdata` beside the executable when that directory is writable, as in a portable
install, otherwise to the system's local data directory. The editor and the game both use it.

## Use

- `InstallLayout::locate_executable()` is the install holding the running executable; `new(root)` takes another root,
  such as the directory Tauri resolves its resources to. `locate_library(file)` finds a library in `bin/`, the only
  place looked: a development build stages its libraries into `target/<profile>/bin/`, so no checkout path is compiled
  in. `locate_derived_data()` is `derived-data/` where the install holds it.
- `DataDirectories::for_identifier(identifier)` takes the local data directory from the bundle identifier
  (`com.xrf.editor`, `com.xrf.game`), so directories are known before anything else runs: the identifier's directory in
  `%LOCALAPPDATA%` on Windows, `~/Library/Application Support` on macOS, and `$XDG_DATA_HOME` or `~/.local/share`
  elsewhere. `new(local_data)` sets it directly.
- `get_app_data_directories()` lists candidate data directories, best first. `get_logs_directories()` lists the `logs`
  directory in each; applications sharing an `appdata` share it.
- `DataCache::Game` and `DataCache::Editor` name each application's caches, `cache/game` and `cache/editor` within a
  data directory (`get_path()`), apart because each application prunes only its own. `DataCache::find(relative)` tells
  which caches a path within a data directory lies in.
- `get_writable_executable_directory()` checks once per run whether the executable's directory is writable, by writing
  and removing a probe file, so every caller gets the same answer.

Each application decides what it stores in these directories.

## Checks

Run `cargo test --locked -p xrf-directories` from the repository root.
