# xrf-editor-levels

Levels in XRF Editor. A compiled level opens as a document whose parts each have their own query and
follow their files; it shows in a viewport through `xrf-editor-render`, and the level viewer captures and exports it. A
Level Editor scene, the source a level is built from, opens and shows the same way, each object a model compiled from
its `.object`. A scene builds into a level, and a level decompiles into a scene, as jobs.

Formats come from other crates: level files from `xrf-level`, the spawn from `xrf-spawn`, weather from
`xrf-environment`, scenes from `xrf-editable-level` and scene objects from `xrf-object-visual`. A level's data parts
and weather live in `xrf-level-source`; its objects, sound, drawn parts and render source live in
`xrf-level-presentation`. Neither knows the application. This plugin holds what the application adds.

## Layout

- `level`: the open levels (`SelectedLevels`), the open request (`LevelOpenRequest`), and how a query of an open level
  is answered on the pool (`LevelAnswer`).
- `render`: the shown levels (`ShownLevels`) and how a shown level follows a commit (`LevelSceneSubscriber`). Levels
  and scenes share one map of shown sources (`ShownSources`), and each source follows its session (`ShownSource`).
- `viewer`: the level viewer's files in the application's data: views, screenshots, level map captures and their
  exports, with the map's annotations of logic volumes, patrols and graph points.
- `scene`: a Level Editor scene as a document, each piece a part with its own query:
  - `document`, `description`: the source (`SceneSource`, a `.level` whose directory roots the search), how an open
    reads the `.level` and each tool's part files (`OpenedScene`), the open scenes (`SelectedScenes`), the game data
    each is drawn with (`SceneGameData`), and what the page is shown.
  - `objects`, `binary`, `problem`: the object tools' typed objects, group members under their own tool
    (`SceneObjectsPart`); the binary tools' counts (`SceneBinaryToolsPart`); and what the editor would skip or refuse of
    a part, kept as a problem on its tool.
  - `draw`: the drawn scene objects, their extent and spheres, and those not drawn because their `.object` is missing
    or unreadable (`SceneDrawPart`).
  - `spawn`: spawn points drawn as their entities' models, as the SDK editor draws them: those whose packet names a
    visual (`LevelSpawnDataFields::read_visual`) in the scene's game data (`SceneSpawnModelsPart`), and those visuals,
    read through `xrf-level-source`'s `SpawnVisualReader` (`SceneSpawnVisualsPart`).
  - `helpers`: objects without geometry drawn as helpers (`SceneHelpersPart`), one per object of a tool in
    `SCENE_HELPER_TOOLS`; a spawn point drawn as its model keeps its attached volume and loses its icon.
  - `render`: the scene as the renderer draws it (`SceneRenderSource`): no sectors, scene objects in the props group
    and spawn models in the items group, lit by the open sky. A model that fails to compile or read is left out and
    reported in the viewport's problems.
    - `SceneRenderId`: the id every drawn thing of an object carries (model, lighting, hiding, selection, helper and
      pick): the tool's place in `SceneToolKind::ALL` above `SCENE_RENDER_INDEX_BITS` of the object's index.
    - `SceneRenderSpace`: engine space mirrored through `z`.
    - `SceneObjectSphere`: one object's framing for a camera.
    - `ShownScenes`: the shown scenes. `SceneRenderSubscriber` moves each through a commit and reloads the renderer
      parts fed by its stale session parts (`SceneRenderParts`).
- `rawdata`: building a scene into a level, optionally compiling it (`LevelBuildRun`), and decompiling a level into a
  scene, run as jobs, and how each ended.
- `commands/`:
  - `level/`: lists the compiled levels, and opens, restores, closes and shows one.
  - `appearance/`: describes the open level's surfaces, textures, weather and console defaults, and reads any weather
    cycle.
  - `layout/`: describes its map, start and spawn objects.
  - `rawdata/`: builds a scene into a level and decompiles a level into a scene.
  - `scene/`: opens, restores, closes and shows a scene, describes its objects, binary tools, drawing and helpers, and
    locates one object.
  - `sound/`: describes the shown level's sound, and plays its music by hand.
  - The viewer's commands are in `viewer/commands/`.
- `report`: what the plugin logs of its scenes (`SceneReport`); a level's lines are `LevelReport`'s and
  `LevelPresentationReport`'s.
- `plugin` and `ipc`: `LevelsPlugin` and its command domain.
- `tests/`: the crate's tests and scene fixtures; level builders are `xrf_level_source::fixtures`.

## In the application

`LevelsPlugin` manages `SelectedLevels`, `SelectedScenes`, `ShownLevels` and `ShownScenes`. It needs the render plugin
set up first, since a shown level is drawn in its `WorldState`.

- An open level records what it and its parts read. A commit keeps the parts it did not touch and reads the level
  again on the pool when it moved one of the level's own files.
- An open scene records its `.level`, its part directory's listing and every part file it read; a commit to any of
  them, or a part file added or removed, reads it again on the pool. Its objects and drawing parts record where they
  looked for library objects and what they read, so an `.object` added, removed or changed moves those parts alone.
- A shown scene follows its session through every commit, keeping the same renderer scene:
  - a kept scene reloads what its stale parts fed;
  - a scene read again reloads everything it draws;
  - a scene still being read, left stale, or failed stays as drawn.

  The page shows a session once.

The `levels` domain serves the bulk route `read_screenshot` and runs the jobs `levels.build`, `levels.decompile` and
`levels.capture-map`.

## Checks

Run `cargo test -p xrf-editor-levels` from the repository root.
