# xrf-level-presentation

Draws and plays a level that [xrf-level-source](../xrf-level-source/README.md) opened. It provides the
`WorldSceneSource` that [xrf-world](../xrf-world/README.md) plays and [xrf-renderer](../xrf-renderer/README.md) draws,
plus the level's sound, objects, helpers and draw-only parts. A host that only simulates needs `xrf-level-source` alone.

## Show a level

1. `OpenedLevel::read` in `xrf-level-source` opens the level. The host keeps it as a `SessionSnapshot<SelectedLevel>`.
2. `LevelRenderSource::new(snapshot, host, audio)` creates the source the world shows. It reads through the shared
   `XrayVfsHost` and plays sound through `LevelAudio`. `LevelRenderSource::new_silent` is for a host that only takes
   pictures.
3. `LevelRenderSource::follow(next)` draws a later snapshot of the same session and keeps the resolved textures.
4. `LevelRenderParts` maps a session's stale parts to its scene: which parts restream the scene and which renderer parts
   reload.

`convert_texture_reference` turns a `LevelTextureReference` into the `ResolvedTexture` the renderer's texture resolver
reads, for hosts that draw their own spawned visuals.

Level objects, the `LevelObject` values an outliner, picks and helpers share, come from the spawn, the companion files
and the static lights. Each has a `LevelObjectId`, and its kind gives the helper icon.

Sounds play by the rules that [xrf-sound-definition](../xrf-sound-definition/README.md) reads from the tree. A tree that
declares none, or one that is refused, plays by the comments in the sounds.

Readers return `XrfResult`, as those of `xrf-level-source` do, and the renderer and world traits pass the errors on
unchanged.

## Features

- `typescript-bindings` derives Specta types and registers constants for the editor page.
- `fixtures` exposes test reads to host tests, such as whether a following render source shares its textures.

## Checks

Run `cargo test --locked -p xrf-level-presentation` from the repository root.
`cargo bench -p xrf-level-presentation --bench objects` times listing a level's objects and their helpers.
