# xray-editable-level

Reads and writes the Level Editor's scenes, the source a compiled level is built from.

A scene (`EScene` in the editor) is a `.level` main file under `$maps$` and a directory of the same name beside it, with
one part file per editor tool. [xray-editable-object](../xray-editable-object/README.md) reads the `.object` files a
scene places.

An `EditableLevelScene` writes its files back byte for byte. A typed tool's `to_part` writes the two chunks of its part
in the editor's order, so a part stored in another order comes back reordered.

## Read a scene

```rust,no_run
use xray_editable_level::{EditableLevelPart, EditableLevelScene};

fn main() -> xrf_error::XrfResult {
  let scene = EditableLevelScene::read_from_path(&"rawdata/levels/labx8.level")?;

  println!("builds to {}", scene.level.get_level_options()?.level_path);

  for tool in &scene.tools {
    for part in &tool.parts {
      if let EditableLevelPart::Text(part) = part {
        println!("{}: {} objects", tool.name, part.get_objects()?.len());
      }
    }
  }

  Ok(())
}
```

## Files and types

| Type                 | File                                  | Holds                                                                   |
| -------------------- | ------------------------------------- | ----------------------------------------------------------------------- |
| `EditableLevelFile`  | `<name>.level`                        | Version, GUID, level options, build parameters, camera, owner tag       |
| `EditableTextPart`   | `<name>\<tool>.part`, saved as text   | GUID, `[main]`, `[modif]`, `[object_N]` and the sections named after it |
| `EditableBinaryPart` | `<name>\<tool>.part`, saved as chunks | GUID chunk `0x7000`, the tool's stream in chunk `0x8000`, and its class |
| `EditableLevelScene` | The `.level` and its part directory   | The main file and each tool's parts                                     |

`EditableLevelScene::read_from_source` finds the parts as the editor does, over any `EditableScenePartSource` that lists
and reads the part directory. `read_from_path` reads the host directory.

- A part file starting with `[` is text. Any other is chunks, whose data chunk is the class of the tool the file is
  named after (`EditableBinaryPart::get_tool_class_id`), where it has one.
- A tool's numbered files (`group.part1`, `group.part2`) follow its first until one is missing.
- A file that does not read stops its tool there. `read_from_source` records the file and the reason in
  `EditableSceneRead::files`, and `read_from_path` refuses the scene.
- A part carrying another scene's GUID refuses the scene, since the editor would open it without that tool's objects.
- Files with other names, such as the editor's `.~part` backups, are not part of the scene.

### Text files

The `.level` and text parts are written as `CInifile::save_as` (`xrCore/xr_ini.cpp`) writes them: `EDITABLE_INI_FORMAT`,
a format of [xrf-ini](../xrf-ini/README.md). Each keeps the whole `IniFile` as its `ini` field, which is what writes
back.

- A value may be a double-quoted string spanning lines, as a spawn object's custom data is, and its lines are kept. The
  engine's `Load` reads them through `IReader::r_string`, which skips every line end in a row: it drops blank lines
  straight after the key's line, keeps one of several blank lines in a row, and cuts the key's line at a `;`, its
  closing quote being on a later line.
- A key set twice keeps its last value, which other tools' scenes need: bardak's converter writes a glow's `flags`
  twice.
- A file edited by hand can hold what `save_as` never writes. `xrf-ini` keeps `1 ; note` whole and `[A]` apart from
  `[a]`, where the engine reads `1` and one section.
- Values are written exactly as set. The engine reformats some as it saves them, writing a list as `1, 2, 3`; format a
  value that way before setting it when the output must match the editor's byte for byte.
- Typed getters and setters work on top of the text: `EditableLevelOptions`, `EditableBuildParams`,
  `EditableLevelCamera`, `EditablePartHeader`, and `EditablePartObject` for the class, name and transform of an object.
- A spawn's data is its `[object_N_spawndata]` section, one numbered field per value of its packet.
- `EditableLevelValue` formats values as the editor does: `%f` floats and `x, y, z` vectors. Not every saved number is
  an `f32` printed with `%f`: `labx8.level`'s camera stands at `-80.052984`, which no `f32` prints as.

### Binary parts

The AI map, detail objects and wall marks are saved as chunks. An `EditableBinaryPart` keeps the tool's stream as bytes,
with its chunk order and any chunk the editor never writes in a `ChunkLayout`, which a typed tool's `to_part` does not
carry over.

Each typed tool reads its chunks whole and keeps one it does not save (xray-re's `0x7777` in all three) in its own
`layout`. Detail objects and wall mark slots are numbered from 0, and the detail slots must fill the header's grid.

| Type                       | Editor               | Holds                                                            |
| -------------------------- | -------------------- | ---------------------------------------------------------------- |
| `EditableWallmarkTool`     | `ESceneWallmarkTool` | The wall mark brush and its decals in slots                      |
| `EditableDetailObjectTool` | `EDetailManager`     | Detail objects, the base texture's colour indices, the slot grid |
| `EditableAiMapTool`        | `ESceneAIMapTool`    | The generator's settings, the node height box, the nodes         |

- **Wall marks** read versions 3 and 4 (`LoadStream`) and write version 4 (`SaveStream`). Each `EditableWallmark` keeps
  its fan's lit vertices, box and sphere, and `get_bounds` computes those of `AddWallmark`. An empty slot stays as
  stored, though the editor drops it on load.
- **Detail objects** (`EditableDetailObject`, `EDetail`) plant a library object by reference, with its scale range,
  density factor and flags. The grid keeps its header, box, base texture, density, snap objects and slots (`DetailSlot`,
  four words a slot). `xray-level`'s `LevelDetailsSlot` reads a slot's corners and light.
- **AI map** settings are `EditableAiMapParams` (`SAIParams`). Each `EditableAiMapNode` (`SAINode`) holds four
  three-byte links, the packed plane normal, the cell and height (`xray-chunk`'s `AiNodePosition`) and the editor's
  flags. `get_node_position` unpacks a node as `UnpackPosition` does.

The SDK's four `detail_object.part` and four `ai_map.part` files, GSC's 6,781-node `labx8` among them, write back byte
for byte.

## Typed objects

An object tool's part reads as an `EditableObjectPart<T>`: the GUID, the `[main]` flags of the tools that keep them,
`[modif]` and the numbered objects. Each `T` is an `EditableToolObject`, which reads and writes its sections as the
editor's `SaveLTX` does. It names its class (`CLASS_ID`), part name (`TOOL_NAME`, the editor's `ClassName`), `[main]`
version and the key of that version (`version`, or the glow tool's `glow_tool_version`).

A part refuses what the tool's `LoadLTX` refuses: another version, missing flags where the tool keeps them, an object of
another class. The tool's other sections stay as stored in `tool_data`: the light tool's `sun_shadow_dir`,
`lcontrol_last_idx` and `[lcontrols]` (read by `EditableLightObject::read_controls` and `read_sun_direction`), and the
scene object tool's `[appendrandom]`.

Groups (`group.part`, `group.part1` and on) hold each group as an `[object_N]` of class 0 and its members as
`[object_N_ingroup_M]`, followed by their own sections (`[object_N_ingroup_M_spawndata]`).

- `EditableGroupTool::read_groups` reads each group as an `EditableCustomObject`.
- `read_grouped_members` reads every member of one class as an `EditableGroupMember` naming its group. A member keeps
  its own transform in the level, and the editor loads it before that tool's own objects.
- Members are taken by number in `0..ingroup_count`, as `EScene::ReadObjectsLTX` loads them, not in string order
  (`ingroup_10` sorts before `ingroup_2`). A member past the count, or a counted one missing, is refused.

| Type                             | Editor              | Holds                                                                                  |
| -------------------------------- | ------------------- | -------------------------------------------------------------------------------------- |
| `EditableCustomObject`           | `CCustomObject`     | Every object's flags, name and transform                                               |
| `EditableObjectTransform`        | `CCustomObject`     | Position, rotation angles and scale, and the matrix they compose                       |
| `EditableShape`                  | `CEditShape`        | A shape's usage and its spheres and boxes, in the object's own space                   |
| `EditableParticleObject`         | `EParticlesObject`  | A placed effect: its `particles.xr` name and game modes                                |
| `EditableSoundSourceObject`      | `ESoundSource`      | A placed sound: file, own position, volume, distances, play windows                    |
| `EditableSoundEnvironmentObject` | `ESoundEnvironment` | A reverb volume: a shape whose first box separates an inner environment from outer     |
| `EditableFogVolumeObject`        | `EFogVolume`        | A fog body: a shape placed by its transform, an emitter or occlusion, a group          |
| `EditableGlowObject`             | `CGlow`             | A light flare: radius, shader, texture and the fixed-size flag                         |
| `EditableLightObject`            | `CLight`            | A light: colour and brightness, range, attenuation, flags, control, fuzzy points       |
| `EditableSceneObject`            | `CSceneObject`      | A placed library object: its `$objects$` reference and flags                           |
| `EditableSectorObject`           | `CSector`           | A sector: colour, default flag, the object meshes it holds, map index                  |
| `EditablePortalObject`           | `CPortal`           | A portal: the sectors in front and behind, and its polygon                             |
| `EditableShapeObject`            | `CEditShape`        | A shape tool's object, and what a spawn point attaches                                 |
| `EditableWayObject`              | `CWayObject`        | A patrol path: points with flags and names, each one's links                           |
| `EditableSpawnPointObject`       | `CSpawnPoint`       | A respawn point, an environment modifier, or an entity: its section, flags, spawn data |

Editor quirks kept:

- A sound source stands at its own `snd_position`. `ESoundSource` overrides `SetPosition`, so its object transform never
  moves.
- `EditableLevelValue::read_u32` reads a `w_u32` field printed with `%d` as `r_u32` does, so the uninitialised high bits
  in GSC's sound source `flags` survive a round trip.
- A sound environment writes its own `version` (18) over the shape's (2). `CEditShape::LoadLTX` reads the shape's fields
  under either.
- A way's links are keyed `link_wp_%4d_%4d`, padded so they sort in the order the editor appends them in.
  `EditableWayObject::check_links` refuses a link to its own point (which `CWayPoint::CreateLink` drops), past the way's
  points, or from or to a point past 9999, on which the editor's `sscanf` asserts.
- An entity's spawn data keeps its section (`name`) and flags (`fl`) apart and its numbered fields as stored.
  `xray-level-rawdata` reads them as the entity's class.
- `EditableShapeObject::get_scaled_elements` is `ApplyScale`, which the build gives an entity's attached shape. A unit
  scale leaves the elements as stored: GSC's build kept a box's negative zero where `mul_43`'s sums would not.

### Transforms

`EditableObjectTransform::to_matrix` composes to the bits the editor exported, as `CCustomObject::OnUpdateTransform`
does: scale, then rotate by `setXYZi` of the negated angles, then translate, through `Fmatrix::mul` in the editor's
order of sums.

- `from_matrix` decomposes a matrix, and `round_as_saved` rounds a transform as its `%f` text reads back.
- `find_saved` tries each angle and scale a `%f` step or two either way until the caller's test passes, since a
  decomposed transform can land a whole step off the saved text.
- `from_matrix_as_saved` finds the saved transform that composes into the exact bits of the matrix, or rounds when none
  does.

The editor's own `%f` prints some floats one unit off in the last digit (`-25.461156` where the float is nearer
`-25.461157`). A typed write differs from the file there but reads back the same.

## Make a scene

- `EditableLevelFile::new` writes every key of `EScene::SaveLTX`, with `EditableLevelOptions::new` for a new level's
  options and `EditableBuildParams::DEFAULT` for the editor's build parameters. Their reserved fields are kept: zero in
  the defaults, leftover memory in GSC's scenes, which the Build copies into `build.prj`.
- `to_scene_tool` of an `EditableObjectPart` or a binary tool gives the tool a scene holds, with the part as its one
  file. `read_from_scene_tool` reads it back, refusing another tool's or one without exactly one part.

A built scene keeps its sections in the order they were set, a read one in its file's order. Both save to the same
bytes, so compare scenes by what they write.

## Errors

Reads refuse what the editor refuses or skips:

- a `.level` of a version other than 5;
- a scene or text part with no GUID, or a part whose GUID is not its scene's;
- a binary part with no GUID chunk, a GUID chunk not 16 bytes long, or no tool data chunk;
- a binary tool's chunk not read whole, numbered children with a gap, or detail slots that do not fill the grid;
- an object `[main]` counts but no section holds (`EditableTextPart::get_objects`).

Writes refuse:

- what [xrf-ini](../xrf-ini/README.md) refuses, and text that would not read back as itself;
- a part file in the scene's directory that the scene would not write (a removed tool, or a numbered file past a tool's
  last), since the editor would read it as part of the scene. Names compare without case and nothing is written then.
  `check_writable` runs this check alone;
- a scene tool whose name is not one file name, or two whose names differ only in case;
- detail slots that do not fill the grid.

## Checks

Run `cargo test --locked -p xray-editable-level` from the repository root.
