# xrf-level-source

Opens a compiled level for a host and provides the `WorldLevelSource` that [xrf-world](../xrf-world/README.md) plays
and [xrf-renderer](../xrf-renderer/README.md) draws. An open level is a small root plus parts read separately, each
kept with its inputs. The crate has no application shell: the editor opens levels as documents through it, and
other native hosts can use the same pieces. Level files are parsed by `xrf-level`, the spawn by `xrf-spawn`, and
weather by `xrf-environment`.

## Open and show a level

1. `OpenedLevel::read(search, source, roots, dialect, engine)` reads the level a `LevelSource` names through an
   [xrf-vfs](../xrf-vfs/README.md) search. It returns a `SessionDerived<SelectedLevel>`: the root, its inputs, and the
   parts read along the way.
2. The host keeps it as an [xrf-session](../xrf-session/README.md) `SessionSnapshot<SelectedLevel>`.
3. `LevelRenderSource::new(snapshot, host, audio)` creates the source the world shows, reading through the shared
   `XrayVfsHost`. `follow(next)` draws a later snapshot of the same session, keeping resolved textures.

`OpenedLevel::derive(snapshot, host)` re-reads an open level with its original inputs, for hosts that follow file
changes.

## Layout

- `level`: the level as a document: its source (`LevelSource`), its `level` bundle, open and re-read
  (`OpenedLevel`), and its host description.
- `parts`: data read beside the bundle, one session part type per file (`Level<Part>Part`), grouped by source:
  `level`, `spawn`, `drawn`, `environment` and `console`. A change to a part's inputs updates only that part.
- `objects`: level objects (`LevelObject`) addressed by `LevelObjectId` for the Outliner, picks and helpers, read from
  the spawn, companion files and static lights.
- `spawn`, `weather`, `console`: spawn objects and new game releases, weather cycles and effects (`weather/render`
  holds renderer-only rain, wet surfaces and thunderbolts), and console lighting settings.
- `sound`: static and zone emitters and music (`LevelWorldSounds`), sound files (`LevelSoundFilesPart`), collision
  geometry with material acoustics (`LevelSoundGeometry`), the sink to the audio thread, and the sequence tee
  (`SequenceSoundTee`).
- `render`: the render source, the part-to-scene mapping (`LevelRenderParts`), audio (`LevelAudio`) and the particle
  collider.
- `visuals`: `SpawnVisualReader` reads spawned visuals beside the level, then in shared meshes, packed, posed at rest
  and dressed, into a session's `SpawnVisuals`.
- `helpers`: helper link lines and kind colours.
- `report`: log messages for reading and showing levels.

## Errors

Readers return `XrfResult`, whose kind says what failed: host I/O (`Io`), a missing file or name (`NotFound`), or data
or input that cannot be used (`Invalid`). Hosts convert errors to text at their boundary, as the editor's levels plugin does into
`TauriResult`; the renderer and world traits take them as they are.

## Features

- `typescript-bindings` derives Specta types and registers constants for the editor's page.
- `fixtures` exposes the test builders (`fixtures`: levels, searches, catalogs and spawned objects) to host tests.

## Checks

Run `cargo test --locked -p xrf-level-source` from the repository root.
