# xrf-model-gltf-import

Reads the models of glTF files into the types the game draws them from: the meshes of
[xrf-mesh](../xrf-mesh/README.md), and the skeleton and the clips of [xrf-skeleton](../xrf-skeleton/README.md).
Any tool may have written the file. [xrf-gltf](../xrf-gltf/README.md) knows the format;
[xrf-model-xray-import](../xrf-model-xray-import/README.md) goes the other way and writes X-Ray's models as such files.

`GltfModelImport::read_parts` returns the mesh of each part that the file's scene draws, with the image of its base
colour, in the order of the nodes:

- Each part is placed as its node is, or its bones are, and turned from glTF's right-handed space into the game's
  left-handed one.
- In a model with bones, a part without a skin moves with the bone it is on. All its parts may be such ones.
- The name of its material, `<texture>\<shader>`, is kept without the `.001` that Blender adds to a second one of a name
  (`GltfMaterialName`). Of what the file says of the material's look, only the image of its base colour is read, with
  the set of texture coordinates that it lies on.
- `GltfModelImport::with_material_remaps` draws other materials in place of those in the file, which makes one file
  serve models of several looks. `list_unused_remaps` lists the replacements of materials that the file does not have.
  A part whose material is replaced has no image.
- Its tangents are left to packing, even when the file has some.
- A node with a mesh whose name starts with `hit_` is a hit shape, and is not drawn.

`GltfModelImport::read_skeleton` returns the bones, a parent before its children, and none for a rigid model:

- A bone stands as its node does in the file, which has to be the pose that the model was bound in. A scale on it or on
  the nodes above is taken off.
- Its hit shape is the node on it named `hit_box_`, `hit_sphere_` or `hit_cylinder_`, as large as that node's mesh. The
  mesh has to be of that form still, within a hundredth of its size.
- Its surface, mass and joint, and whether rays and physics pass it over, are not in the file. They are those of the
  rig given by `GltfModelImport::with_rig`, by the bone's name in any case. A bone that the rig does not name has no
  surface and no mass, and is welded to the one above.
- A joint turns as its kind says: a ball within its limits, a wheel freely about Z and within the limit of X, a slider
  within the limit of Z, and a free one every way. The slide of a slider, the friction and strength of a joint, the
  centre of a mass, and what fog does are not read yet.

`GltfClipImport::read` returns the clips of a file, of a model or of nothing but its bones, as a `ClipSetSource` of
[xrf-model-definition](../xrf-model-definition/README.md) describes them:

- A clip has a pose for each frame of the set's `rate`, whatever keys the file has and however it goes from one to the
  next. The keys are sampled when the clip first plays.
- A frame is against the bone above, as the bind pose is: the root takes in how the nodes above it stand, and every bone
  the scale that was taken off the one above. A bone may also change its scale.
- What a clip does not move of a bone it moves stays as at rest, and what it moves that is no bone is passed over.
- A clip whose name lacks the set's `prefix` is left out, and so is a layer, which nothing plays yet.
- A mask is one of the rig's, and a clip that names another is refused.
- A mark is timed by the keys: a half is halfway from the first frame to the last.
- `ClipSetSource::undescribed` is for a file that no set describes. Each of its clips plays once, on the whole body, at
  30 frames a second, and has no marks.

`GltfModelSource` reads a file of the game data with the arrays beside it. `find_own_image` finds a picture that the
model brings itself, inside the file or beside it. `ModelImageReference` names it as a texture and reads it:
`models\box\plank.glb#image0` is inside the model, and `models\box\plank.png#image` a file beside it.

- A picture is a PNG or a JPEG of up to 8,192 texels a side.
- An image that names a file has that file, even when the model holds a picture for it too. One under `textures` is the
  game data's texture, which the material's name tells.
- A picture that is written as text in the document is not read.

`ModelTreeRoot::find` finds the root of the game data that a file on disk is in, from the directories around it.

A file is refused whole, with the node or the clip that is at fault:

- a part that is no list of triangles, or lacks normals or texture coordinates;
- a part whose material, or the one put in its place, is not named `<texture>\<shader>`, or that has none;
- a number of a mesh or a node that is not finite, or a node scaled to nothing or placed too far away for a number to
  tell;
- a node that is in the scene twice;
- a model bound in another pose than its bones stand in, or a vertex that more than four of them move;
- a second skeleton, as of another model that was open in the same scene;
- two bones of one name, whatever its case, or one that is sheared or mirrored;
- a part that is on no bone, in a model that has some;
- a hit shape that is on no bone, even in a rigid model, is the second one of a bone, has no mesh, is sheared, or is no
  box, sphere or cylinder as its name tells;
- arrays of over eight million elements in all, counted once for each node that shows them;
- a scene that draws nothing;
- a clip without a name, or two of one name, whatever its case;
- a clip whose times go back, has another number of keys than of times or keys that
  are not in the file, or is too long;
- a clip that moves a bone under an uneven or mirroring scale, which would shear it.

A key that is no rotation or not finite is found when its clip first plays, and only that clip is lost.

`PlacedNode::list_scene` returns the nodes of a scene and where they stand in it, also for a file that would be refused.

`GltfModelImport::list_errors` and `GltfClipImport::list_errors` go on after a fault, and return the first one of each
part, hit shape and clip, those keys too. A fault of the scene or of the bones, such as a second skeleton, is returned
alone.

```rust
use xrf_error::XrfError;
use xrf_gltf::GltfFile;
use xrf_model_gltf_import::GltfModelImport;

let text = br#"{ "asset": { "version": "2.0" }, "scenes": [{ "nodes": [0] }], "nodes": [{ "name": "crate" }] }"#;
let file = GltfFile::read(text, |path| Err(XrfError::not_found(path.to_owned())))?;
let error = GltfModelImport::new(&file)?.read_parts().unwrap_err();

assert!(error.to_string().contains("nothing to draw"));
# Ok::<(), XrfError>(())
```

## Features

`fixtures` exposes a small model to the tests of dependent crates.

## Checks

Run `cargo test --locked -p xrf-model-gltf-import` from the repository root. `cargo bench -p xrf-model-gltf-import`
measures reading the keys of a clip.
