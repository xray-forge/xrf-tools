# xrf-editor-levels

Tauri plugin of XRF Editor for compiled levels and Level Editor scenes. It:

- opens a compiled level as a document, shows it in a viewport through `xrf-editor-render` and plays its sound;
- captures and exports the level viewer's screenshots, level maps, frame sequences and recordings;
- opens and shows a Level Editor scene, the source a level is built from, with each object's model compiled from its
  `.object`;
- builds a scene into a level, optionally compiling it, and decompiles a level into a scene, as jobs.

Formats and shared level code come from other crates:

| Crate                    | Provides                                                |
| ------------------------ | ------------------------------------------------------- |
| `xray-level`             | level files                                             |
| `xray-spawn`             | the spawn                                               |
| `xrf-environment`        | weather                                                 |
| `xray-editable-level`    | scenes                                                  |
| `xrf-object-visual`      | scene object models                                     |
| `xrf-level-source`       | a level's data parts and weather, and the test builders |
| `xrf-level-presentation` | a level's objects, sound, drawn parts and render source |
| `xrf-level-map-renderer` | a level map's plan, tiles and picture formats           |

## Setup

`LevelsPlugin` manages `SelectedLevels`, `SelectedScenes`, `ShownLevels` and `ShownScenes`. Set it up after the render
plugin, whose `WorldState` draws the levels, and after the audio plugin, whose `AudioServer` plays them.

The `levels` command domain also serves the bulk route `read_screenshot` and runs the jobs `levels.build`,
`levels.decompile` and `levels.capture-map`.

## Following files

Levels and scenes record the files they read, and each of their parts has its own query. After a commit:

- A level keeps the parts the commit did not touch. When one of the level's own files moved, it is read again on the
  pool.
- A scene is read again on the pool when its `.level` or a part file changed, or a part file was added or removed.
- A scene's objects and drawing parts also record their library lookups, so an `.object` added, removed or changed
  makes only those parts stale.

The shown picture follows the session:

| Session after the commit    | Shown level                                                           | Shown scene              |
| --------------------------- | --------------------------------------------------------------------- | ------------------------ |
| Kept                        | reloads its stale parts; streamed again if geometry or surfaces moved | reloads its stale parts  |
| Read again                  | streamed again                                                        | reloads everything drawn |
| Being read, stale or failed | stays as drawn                                                        | stays as drawn           |

A shown scene keeps the same renderer scene throughout. The page shows a session once. Closing a session lets its
renderer scene go as soon as no viewport shows it, since opening the same files again starts another session.

## Drawing a scene

- A scene has no sectors and is lit by the open sky. Its objects draw in the props group, its spawn models in the items
  group.
- A spawn point whose packet names a visual of the game data is drawn as that model, as the SDK editor draws it. It
  keeps its attached volume and loses its icon, unless the visual has nothing to draw.
- Other objects without geometry are drawn as helpers, for the tools in `SCENE_HELPER_TOOLS`.
- An object whose `.object` is missing or unreadable is not drawn, and the scene's drawing description lists it. A model
  that fails to compile or read is left out and reported in the viewport's problems.

## Limits

Recordings and sequence videos need Media Foundation, so they are written on Windows only.

## Checks

Run `cargo test -p xrf-editor-levels` from the repository root.
