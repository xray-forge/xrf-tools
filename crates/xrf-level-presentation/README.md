# xrf-level-presentation

Draws and plays a level that [xrf-level-source](../xrf-level-source/README.md) opened. It provides the
`WorldLevelSource` that [xrf-world](../xrf-world/README.md) plays and [xrf-renderer](../xrf-renderer/README.md) draws,
plus the level's sound, objects, helpers and draw-only parts.

Every type here depends on a renderer, world, audio or particle crate, or serves one that does. Level data stays in
`xrf-level-source`, so a host that only simulates builds on that crate alone.

## Show a level

1. `OpenedLevel::read` in `xrf-level-source` opens the level. The host keeps it as a `SessionSnapshot<SelectedLevel>`.
2. `LevelRenderSource::new(snapshot, host, audio)` creates the source the world shows. It reads through the shared
   `XrayVfsHost` and plays sound through `LevelAudio`.
3. `LevelRenderSource::follow(next)` draws a later snapshot of the same session and keeps the resolved textures.
4. `LevelRenderParts` maps a session's stale parts to its scene: which parts restream the scene and which renderer parts
   reload.

`convert_texture_reference` turns a `LevelTextureReference` into the `ResolvedTexture` the renderer's texture resolver
reads. Hosts that draw their own spawned visuals use it.

## Layout

| Module           | Contents                                                                                                    |
| ---------------- | ----------------------------------------------------------------------------------------------------------- |
| `render`         | The render source, `LevelRenderParts`, `LevelAudio`, the particle collider and texture conversion           |
| `parts`          | Draw-only session parts: the AI map and particles (`drawn`), spawned objects' hemi lighting (`spawn`)       |
| `objects`        | `LevelObject` values keyed by `LevelObjectId` for the Outliner, picks and helpers, with the kind table      |
| `spawn`          | Draw categories (`LevelSpawnCategory`), spawn objects the renderer draws, zones the world slows             |
| `weather`        | The weather the world plays and its ambients                                                                |
| `weather/render` | Renderer-only rain, wet surfaces, lens flares and thunderbolts                                              |
| `sound`          | Emitters and music (`LevelWorldSounds`), sound files, acoustic geometry, the audio sink, `SequenceSoundTee` |
| `helpers`        | Helper link lines and kind colours                                                                          |
| `report`         | Log messages for showing and playing levels (`LevelPresentationReport`)                                     |

`objects` reads level objects from the spawn, companion files and static lights, and gives each kind a helper icon.
`sound` builds collision geometry with material acoustics (`LevelSoundGeometry`) and the sound file list
(`LevelSoundFilesPart`).

Readers return `XrfResult`, as those of `xrf-level-source` do, and the renderer and world traits pass the errors on
unchanged.

## Features

- `typescript-bindings` derives Specta types and registers constants for the editor page.
- `fixtures` exposes test reads to host tests, such as whether a following render source shares its textures.

## Checks

Run `cargo test --locked -p xrf-level-presentation` from the repository root.
`cargo bench -p xrf-level-presentation --bench objects` times listing a level's objects and their helpers.
