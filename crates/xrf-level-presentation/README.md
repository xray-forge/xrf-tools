# xrf-level-presentation

Draws and plays a level that [xrf-level-source](../xrf-level-source/README.md) opened: the `WorldLevelSource` that
[xrf-world](../xrf-world/README.md) plays and [xrf-renderer](../xrf-renderer/README.md) draws, the level's sound, its
objects and helpers, and the parts only drawing reads. Every type here names a renderer, world, audio or particle crate,
or serves one that does; the level's data stays in `xrf-level-source`, which a host that only simulates builds on alone.

## Show a level

1. `OpenedLevel::read` in `xrf-level-source` opens the level; the host keeps it as a `SessionSnapshot<SelectedLevel>`.
2. `LevelRenderSource::new(snapshot, host, audio)` creates the source the world shows, reading through the shared
   `XrayVfsHost` and playing through `LevelAudio`. `follow(next)` draws a later snapshot of the same session, keeping
   resolved textures.
3. `LevelRenderParts` maps a session's stale parts to its scene: the parts that restream it and the renderer parts to
   reload.

`convert_texture_reference` turns a level's `LevelTextureReference` into the `ResolvedTexture` the renderer's texture
resolver reads, for hosts that draw spawned visuals of their own.

## Layout

- `render`: the render source, the part-to-scene mapping (`LevelRenderParts`), audio (`LevelAudio`), the particle
  collider and the texture conversion.
- `parts`: the session parts only drawing reads, one type per file: the AI map and particles (`drawn`), and the
  spawned objects' hemi lighting (`spawn`).
- `objects`: level objects (`LevelObject`) addressed by `LevelObjectId` for the Outliner, picks and helpers, read from
  the spawn, companion files and static lights, with the kind table and its helper icons.
- `spawn`: draw categories (`LevelSpawnCategory`), the spawn objects the renderer draws and the zones the world slows.
- `weather`: the weather the world plays and its ambients; `weather/render` holds renderer-only rain, wet surfaces,
  lens flares and thunderbolts.
- `sound`: static and zone emitters and music (`LevelWorldSounds`), sound files (`LevelSoundFilesPart`), collision
  geometry with material acoustics (`LevelSoundGeometry`), the sink to the audio thread, and the sequence tee
  (`SequenceSoundTee`).
- `helpers`: helper link lines and kind colours.
- `report`: log messages for showing and playing levels (`LevelPresentationReport`).

## Errors

Readers return `XrfResult`, as `xrf-level-source`'s do; the renderer and world traits take them as they are.

## Features

- `typescript-bindings` derives Specta types and registers constants for the editor's page.
- `fixtures` exposes test reads to host tests: whether a following render source shares its textures.

## Checks

Run `cargo test --locked -p xrf-level-presentation` from the repository root. `cargo bench -p xrf-level-presentation
--bench objects` times listing a level's objects and their helpers.
