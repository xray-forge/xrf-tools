# xrf-model-xray-import

Turns an X-Ray model (`.ogf`) or motion bank (`.omf`) into glTF files that Blender opens and people edit, and LTX
definitions of what has no shape. [xrf-gltf](../xrf-gltf/README.md) writes the files,
[xrf-model-definition](../xrf-model-definition/README.md) the definitions, and [xrf-visual](../xrf-visual/README.md)
decodes the geometry.

```rust,no_run
use xrf_gltf::GltfFormat;
use xrf_model_xray_import::{SharedRigs, XrayModelImport, XrayMotionImport};
use xrf_vfs::{XrayLogicalPath, XrayMountMode, XraySearchPlan};

fn main() -> xrf_error::XrfResult {
  let search = XraySearchPlan::new()
    .with_root_mode("gamedata", "gamedata", XrayMountMode::Directory)?
    .open()?;
  let path = XrayLogicalPath::new("meshes\\dynamics\\weapons\\wpn_ak74\\wpn_ak74.ogf")?;
  let model = XrayModelImport::new(&search, GltfFormat::Binary).import(search.read(path.as_str())?, &path)?;

  println!("{}: {} bytes, {} textures", model.path, model.content.bytes.len(), model.textures.len());
  println!("{}", model.format_definitions(&SharedRigs::default().name_rig(&model)));

  let path = XrayLogicalPath::new("meshes\\dynamics\\weapons\\wpn_ak74\\wpn_ak74_hud_animation.omf")?;

  for file in XrayMotionImport::new(&search, GltfFormat::Binary).import(search.read(path.as_str())?, &path)? {
    println!("{}: {} clips\n{}", file.path, file.clip_set.clips.len(), file.format_definitions());
  }

  Ok(())
}
```

## Import a tree

`ModelTreeImport` converts many models and banks at once, on every worker of the current pool, and writes them as a
tree. `xrf-cli model import-xray` and `xrf-game import-xray-definitions` both run it.

```rust,no_run
use std::path::Path;

use xrf_gltf::GltfFormat;
use xrf_model_xray_import::{ModelSourceFile, ModelTreeImport};
use xrf_vfs::{XrayMountMode, XraySearchPlan};

fn main() -> xrf_error::XrfResult {
  let import = ModelTreeImport {
    destination: Path::new("gamedata"),
    search: XraySearchPlan::new()
      .with_root_mode("gamedata", "gamedata", XrayMountMode::Directory)?
      .open()?,
    format: GltfFormat::Binary,
    is_forced: false,
    is_copying_textures: false,
  };
  let report = import.stage(ModelSourceFile::list_all(&import.search)?)?.publish()?;

  println!("{} of {} models", report.imported, report.checked);

  Ok(())
}
```

- **Sources.** `ModelSourceFile::list_all` takes the models and banks of the searched tree, loose or in archives. A file
  outside of it is a `ModelSourceFile::Host`, with the place it is to have.
- **Order.** Models come before banks, each by place, whatever order they are given in. So one tree gives the same
  variants and rigs every time.
- **Two steps.** `stage` converts everything and writes it beside its places. It refuses a file in the way unless
  `is_forced`. `publish` puts it in place and removes what an earlier import wrote for the same sources and this one did
  not. Dropped before that, an import changes no file.
- **Report.** A source that cannot be converted is one of `ModelImportReport::findings`, and the others are still
  written. `list_warnings` and `list_results` tell the rest as lines.

## What a model becomes

- **Tree.** A model keeps its name and its place, under `models` in place of X-Ray's `meshes`: `meshes\a\b.ogf` becomes
  `models\a\b.glb`, or `b.gltf` with `b.bin` in the other form. This page writes `.glb` for either. Its textures are
  named by a path relative to the file, `../../textures/...dds`, so the caller copies `ImportedModel::textures` into the
  same tree.
- **Scene.** One node, `<file>_model`, holds the root bones and the mesh, `<file>_mesh`.
- **Space.** Metres with Y up and the front at +Z, as in X-Ray. glTF is right-handed and X-Ray is not, so the X axis is
  negated. The renderer negates Z instead, so a reader for it turns the model half a circle about Y.
- **Skeleton.** Each bone is a node with its bind pose under its parent, and one skin lists all bones in the file's
  order.
- **Mesh.** Each part of the model is one primitive, with positions, normals, texture coordinates and up to four bones a
  vertex. A bone named twice by one vertex is named once, with the sum of its weights. Equal vertices become one.
- **Hit shapes.** The shape by which a bone is hit and stands in physics is a node under it with a mesh of its own:
  `hit_box_<bone>`, `hit_sphere_<bone>` or `hit_cylinder_<bone>`, the cylinder along its own Y. Move, turn or scale it
  as an object: its size is that of the mesh's bounds times the node's scale. A box may be flat, and its flat side grows
  only by editing the mesh. The `hit_shape` material does no more than make a shape see-through.
- **Material.** Its name is the texture and the shader in lower case, the shader's `\` written as `.`:
  `wpn\wpn_ak74\models.model`. Parts with the same name share it. It holds the texture for a viewer to show; how the
  surface is drawn is not in the file.
- **Variants.** Many X-Ray models are one shape in other textures. `SharedSources::share` makes such a model a variant:
  its definitions name the file of the first model it is asked for with that shape, and the materials to draw instead,
  so its own file is not needed. Ask in a fixed order. Models are alike when their files are equal but for materials and
  the model's name. One whose single material would have to become two keeps its file. `SharedSources::keeping` leaves a
  file that an earlier import wrote to its own model.

The textures are DDS files, which Blender opens. Core glTF names only PNG and JPEG, so a strict validator reports them.

Not kept: tangents and binormals, which follow from the mesh, every detail level but the finest, and the name of the
model that X-Ray draws from afar.

## What its definitions say

`ImportedModel::format_definitions` writes them for `definitions\models\a\b.ltx`, the place that
`XrayModelImport::name_definitions` gives for `models\a\b.glb`.

- **Names.** A definition is named by the model's place: `meshes\a\b.ogf` is `a.b`. Definitions allow lowercase letters,
  digits, `_` and `-`, so any other character of a name becomes `_`, and a name that is a number gets `_` before it.
  Bones and clips have the same name in the `.glb`.
- **Rig.** Models with the same rig share one when they play a bank in common. `SharedRigs::name_rig` gives the name,
  that of the first model it is asked for, so ask in a fixed order. `ImportedModel::format_rig` writes that model's rig
  for a file of its own, `b.rig.ltx`, so the others keep it when a mod replaces the model's file. `SharedRigs::keeping`
  leaves a model the rig that an earlier import wrote for it.
- **Joints.** Turns are degrees about the bone's own axes in the `.glb`, the way Blender turns them. X-Ray stores each
  limit negated, and the mirrored X axis turns Y and Z the other way round. A root bone has no joint. The spring and
  damping factors are dropped, since they tune X-Ray's own solver.
- **Masks.** The partitions of the banks a model plays, with the bones that X-Ray's own `<model>.ltx` lists for them
  when there is one. A bank with one partition moves the whole body and has no mask.
- **Clip sets.** A model names the banks it plays, `a\b.omf` as `a.b`, which also stands for each file of a bank that
  was split. The last bank comes first, since X-Ray takes a clip from the last bank that has it. A bank that is not
  found is named all the same.
- **User data.** It stays the INI text it is, now in UTF-8, in `ImportedModel::user_data`. No definition says what it
  holds.
- **Provenance.** Who made the model, from which file and when. The converter's name and the day it ran are dropped.

## What motions become

- **Files.** The motions a model holds itself are clips in the model's file. A bank becomes a file of its own with the
  skeleton and no mesh: `meshes\a\b.omf` becomes `models\a\b.glb`.
- **Groups.** A bank of more than 100 motions becomes a directory, `models\a\b\<group>.glb`. A group is the motions
  whose names begin with the same word, or the same words where one word has over 100. Those with fewer than 10 of their
  kind go to `other`, or to `<words>_other` below such words, which alone may be larger than 100.
- **Clip names.** A clip is named `<source>_<motion>`, where the source is the file's name without `_hud` and
  `_animation`: `idle` of `wpn_hand_ak74_hud_animation.omf` is `wpn_hand_ak74_idle`. A gun and the hands on it name
  their motions alike, and Blender renames the second of two equal names.
- **Skeleton.** A bank names its bones and not how they hang together. The skeleton is that of a model of the search
  that plays the bank, or else of any that has all its bones; the smallest one wins. A model whose skeleton is refused
  below does not count.
- **Keys.** One a frame at 30 frames a second, and a single one where a bone is held. Rotations keep the 16 bits X-Ray
  stores. Set Blender's scene to 30 frames a second before the import, or the keys fall between its frames.
- **End.** A clip ends at its last frame, and where no bone moves in it, a second key there keeps its length. X-Ray
  plays one frame more, in which a loop turns back to the first key.
- **Definitions.** `ImportedClips::format_definitions` writes the clip set. Blend rates become seconds as the engine
  blends, which never takes a cycle out sooner than it brings it in. A rate of zero is an instant change. The flags for
  no mixing, foot steps and the weapon bone are dropped, since they change nothing in the engine.
- **Layers.** An effect becomes a layer on its bone, or on the root when it names none.
- **Marks.** Each interval is a mark, as fractions of the clip, cut to its ends. A mark without intervals is kept.

## What the result reports

An import that succeeds may still have left something out or changed it:

- `missing_textures` lists the textures the search does not hold. Their materials keep the name and show no image.
- `missing_banks` lists the motion banks a model names and the search does not hold.
- `unread_files` names the motion banks, and the `<model>.ltx` that lists partitions anew, that the search holds and that
  do not read, with the reason. The model is imported without their partitions.
- `repaired_vertices` counts the vertices whose texture coordinates were not numbers, and are now zero, and those that
  had no normal, and take that of the triangles around them, or up when these have no area.
- `skipped_shapes` names the bones whose hit shape was left out, because its kind is unknown or its numbers describe no
  shape.
- `skipped_joints` names the bones whose mass and joint were left out, because the kind is unknown or a limit is not a
  number.
- `skipped_translations` names the clips and bones whose translation was left out, because it is not a number. Such a
  bone stays where its bind pose has it.

## What is refused

A model, with the motions it holds, or a bank is imported whole or not at all. An error names the reason:

- A part cannot be decoded, names no texture or shader, or has more than 65,535 vertices.
- A position is not a number, bone weights do not sum to one, or a weight is below zero by more than rounding to two
  decimals explains. A smaller negative weight becomes zero, and the others are scaled to sum to one.
- A bone has no bind pose, names a parent the model does not have, or shares its name with another.
- A motion shares its name with another, or a key of it is no rotation.
- The motions move no bone, or one twice.
- No model has all the bones a bank moves, or none plays the bank and those that have the bones connect them in
  different ways.

## Checks

Run `cargo test --locked -p xrf-model-xray-import` from the repository root.
