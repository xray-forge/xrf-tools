# xrf-level-source

Opens a compiled level as data: its bundle, spawn, configs and weather. An open level is a small root plus separately
read parts, each kept with its inputs.

The crate depends on no renderer, world, audio or particle crate;
[xrf-level-presentation](../xrf-level-presentation/README.md) draws and plays what it opens. `xray-level` parses the
level files, `xray-spawn` the spawn and `xrf-environment` the weather.

## Open a level

1. `OpenedLevel::read(search, source, roots, dialect, engine)` reads the level a `LevelSource` names through an
   [xrf-vfs](../xrf-vfs/README.md) search. It returns a `SessionDerived<SelectedLevel>`: the root, its inputs, and the
   parts read along the way.
2. The host keeps it as an [xrf-session](../xrf-session/README.md) `SessionSnapshot<SelectedLevel>`.

`OpenedLevel::derive(snapshot, host)` re-reads an open level with its original inputs, for hosts that follow file
changes.

## Layout

- `level`: the level's source (`LevelSource`), its `level` bundle, opening and re-reading it (`OpenedLevel`), and its
  host description.
- `parts`: data read beside the bundle as session parts (`Level<Part>Part`), grouped by source: `level`, `spawn`,
  `drawn`, `environment` and `console`. A change to a part's inputs updates only that part.
- `spawn`: spawn object details and new game releases.
- `weather`: weather cycles, their textures and file lookup (`LevelWeatherSource`).
- `console`: console lighting settings.
- `visuals`: spawned visuals, packed, posed at rest and dressed. `SpawnVisualFiles` finds them beside the level, then
  among the shared models. `SpawnVisualReader` reads them and keeps them in a session's `SpawnVisuals`. Shared, an authored model is under `models` and
  X-Ray's under `meshes`, by the same path below. In either place the highest-priority root with a file of that name
  answers, with an authored `.glb` or `.gltf` before X-Ray's `.ogf`, so a mod's `.ogf` wins over the game's `.glb`. The
  `model` definition of a shared model's name comes before both of its root, and may draw the file of another model with
  other materials. A higher root replaces it by a file of the visual's name, but for the definition's own `source`,
  which stays under it. An authored model with bones plays the clips of the clip sets that its definition names, and
  before them those of its own file, unless a set is of that file. Of two clips of one name the first plays. Models
  share the clips of a file that their sets have in common. A set of another file that does not read is logged and left
  out. The bones have the surfaces, masses and joints of the rig that the definition names. A picture that the model
  brings for a material is drawn in place of the material's texture. A model that does not read is refused whole: a box
  half a metre wide is drawn for it, `SpawnVisual::refusal` tells why, and a prop without bones collides as that box.
  For a picture of a model alone, `SpawnVisualReader::read_bind_pose` finds it the same way and returns a
  `BindPoseVisual`: no clip is read, nothing is kept, and a refused model is an error.
- `report`: log messages for reading levels (`LevelReport`).

## Errors

Readers return `XrfResult`, whose kind says what failed: host I/O (`Io`), a missing file or name (`NotFound`), or data
or input that cannot be used (`Invalid`). Hosts convert errors to text at their boundary.

## Features

- `typescript-bindings` derives Specta types and registers constants for the editor's page.
- `fixtures` exposes the test builders (`fixtures`: levels, searches, catalogs and spawned objects) to host tests.

## Checks

Run `cargo test --locked -p xrf-level-source` from the repository root.
