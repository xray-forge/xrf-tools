# xrf-level-source

Opens a compiled level for a host as data: its bundle, spawn, configs, weather and the parts read beside them. An open
level is a small root plus parts read separately, each kept with its inputs. The crate names no renderer, world, audio
or particle crate, so a host that only simulates builds on it alone;
[xrf-level-presentation](../xrf-level-presentation/README.md) draws and plays what it opens. It has no application
shell: the editor opens levels as documents through it, and other native hosts can use the same pieces. Level files are
parsed by `xrf-level`, the spawn by `xrf-spawn`, and weather by `xrf-environment`.

## Open a level

1. `OpenedLevel::read(search, source, roots, dialect, engine)` reads the level a `LevelSource` names through an
   [xrf-vfs](../xrf-vfs/README.md) search. It returns a `SessionDerived<SelectedLevel>`: the root, its inputs, and the
   parts read along the way.
2. The host keeps it as an [xrf-session](../xrf-session/README.md) `SessionSnapshot<SelectedLevel>`.

`OpenedLevel::derive(snapshot, host)` re-reads an open level with its original inputs, for hosts that follow file
changes.

## Layout

- `level`: the level as a document: its source (`LevelSource`), its `level` bundle, open and re-read
  (`OpenedLevel`), and its host description.
- `parts`: data read beside the bundle, one session part type per file (`Level<Part>Part`), grouped by source:
  `level`, `spawn`, `drawn`, `environment` and `console`. A change to a part's inputs updates only that part.
- `spawn`, `weather`, `console`: spawn object details and new game releases, weather cycles, their textures and file
  lookup (`LevelWeatherSource`), and console lighting settings.
- `visuals`: `SpawnVisualReader` reads spawned visuals beside the level, then in shared meshes, packed, posed at rest
  and dressed, into a session's `SpawnVisuals`.
- `report`: log messages for reading levels (`LevelReport`).

## Errors

Readers return `XrfResult`, whose kind says what failed: host I/O (`Io`), a missing file or name (`NotFound`), or data
or input that cannot be used (`Invalid`). Hosts convert errors to text at their boundary, as the editor's levels plugin
does into `TauriResult`.

## Features

- `typescript-bindings` derives Specta types and registers constants for the editor's page.
- `fixtures` exposes the test builders (`fixtures`: levels, searches, catalogs and spawned objects) to host tests.

## Checks

Run `cargo test --locked -p xrf-level-source` from the repository root.
