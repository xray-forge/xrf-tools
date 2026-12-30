# xrf-model-xray-import

Turns an X-Ray model (`.ogf`) or motion bank (`.omf`) into glTF files that Blender opens and people edit.
[xrf-gltf](../xrf-gltf/README.md) writes the files, and [xrf-visual](../xrf-visual/README.md) decodes the geometry.

```rust,no_run
use xrf_model_xray_import::{XrayModelImport, XrayMotionImport};
use xrf_vfs::{XrayLogicalPath, XrayMountMode, XraySearchPlan};

fn main() -> xrf_error::XrfResult {
  let search = XraySearchPlan::new()
    .with_root_mode("gamedata", "gamedata", XrayMountMode::Directory)?
    .open()?;
  let path = XrayLogicalPath::new("meshes\\dynamics\\weapons\\wpn_ak74\\wpn_ak74.ogf")?;
  let model = XrayModelImport::new(&search).import(search.read(path.as_str())?, &path)?;

  println!("{}: {} bytes, {} textures", model.path, model.bytes.len(), model.textures.len());

  let path = XrayLogicalPath::new("meshes\\dynamics\\weapons\\wpn_ak74\\wpn_ak74_hud_animation.omf")?;

  for file in XrayMotionImport::new(&search).import(search.read(path.as_str())?, &path)? {
    println!("{}: {} clips", file.path, file.clips);
  }

  Ok(())
}
```

## What a model becomes

- **Tree.** A model keeps its place and name: `meshes\a\b.ogf` becomes `meshes\a\b.glb`. Its textures are named by a
  path relative to the file, `../../textures/...dds`, so the caller copies `ImportedModel::textures` into the same tree.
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

The textures are DDS files, which Blender opens. Core glTF names only PNG and JPEG, so a strict validator reports them.

Not kept yet, and without a word in the result: joints, masses, the surface and the flags of a hit shape, references to
motion banks, user data, the reference to a distant model, and the description of who made the file. Not kept at
all: tangents and binormals, which follow from the mesh, and every detail level but the finest.

## What motions become

- **Files.** The motions a model holds itself are clips in the model's file. A bank becomes a file of its own with the
  skeleton and no mesh: `meshes\a\b.omf` becomes `meshes\a\b.glb`.
- **Groups.** A bank of more than 100 motions becomes a directory, `meshes\a\b\<group>.glb`. A group is the motions
  whose names begin with the same word, or the same words where one word has over 100. Those with fewer than 10 of their
  kind go to `other`, or to `<words>_other` below such words, which alone may be larger than 100.
- **Names.** A clip is named `<source>_<motion>`, where the source is the file's name without `_hud` and `_animation`:
  `idle` of `wpn_hand_ak74_hud_animation.omf` is `wpn_hand_ak74_idle`. A gun and the hands on it name their motions
  alike, and Blender renames the second of two equal names.
- **Skeleton.** A bank names its bones and not how they hang together. The skeleton is that of a model of the search
  that plays the bank, or else of any that has all its bones; the smallest one wins. A model whose skeleton is refused
  below does not count.
- **Keys.** One a frame at 30 frames a second, and a single one where a bone is held. Rotations keep the 16 bits X-Ray
  stores. Set Blender's scene to 30 frames a second before the import, or the keys fall between its frames.
- **End.** A clip ends at its last frame, and where no bone moves in it, a second key there keeps its length. X-Ray
  plays one frame more, in which a loop turns back to the first key.

Not kept yet: a motion's speed, blend times, flags and marks, and the partitions of a bank.

## What the result reports

An import that succeeds may still have left something out or changed it:

- `missing_textures` lists the textures the search does not hold. Their materials keep the name and show no image.
- `repaired_vertices` counts the vertices whose texture coordinates were not numbers, and are now zero.
- `skipped_shapes` names the bones whose hit shape was left out, because its kind is unknown or its numbers describe no
  shape.
- `skipped_translations` names the clips and bones whose translation was left out, because it is not a number. Such a
  bone stays where its bind pose has it.

## What is refused

A model, with the motions it holds, or a bank is imported whole or not at all. An error names the reason:

- A part cannot be decoded, names no texture or shader, or has more than 65,535 vertices.
- A position is not a number, a normal has no length, or bone weights do not sum to one.
- A bone has no bind pose, names a parent the model does not have, or shares its name with another.
- A motion shares its name with another, or a key of it is no rotation.
- The motions move no bone, or one twice.
- No model has all the bones a bank moves, or none plays the bank and those that have the bones connect them in
  different ways.

## Checks

Run `cargo test --locked -p xrf-model-xray-import` from the repository root.
