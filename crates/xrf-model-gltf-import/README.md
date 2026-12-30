# xrf-model-gltf-import

Reads the models of glTF files into the types the game draws them from, the meshes of [xrf-mesh](../xrf-mesh/README.md)
and the skeleton of [xrf-skeleton](../xrf-skeleton/README.md).
Any tool may have written the file. [xrf-gltf](../xrf-gltf/README.md) knows the format;
[xrf-model-xray-import](../xrf-model-xray-import/README.md) goes the other way and writes X-Ray's models as such files.

`GltfModelImport::read_meshes` returns one mesh for each part that the file's scene draws, in the order of the nodes:

- Each part is placed as its node is, or its bones are, and turned from glTF's right-handed space into the game's
  left-handed one.
- In a model with bones, a part without a skin moves with the bone it is on. All its parts may be such ones.
- The name of its material is kept, without the `.001` that Blender adds to a second one of a name
  (`GltfMaterialName`). What the file says of the material's look is not read.
- Its tangents are left to packing, even when the file has some.
- A node with a mesh whose name starts with `hit_` is a hit shape, and is not drawn.

`GltfModelImport::read_skeleton` returns the bones, a parent before its children, and none for a rigid model:

- A bone stands as its node does in the file, which has to be the pose that the model was bound in. A scale on it or on
  the nodes above is taken off.
- Its hit shape is the node on it named `hit_box_`, `hit_sphere_` or `hit_cylinder_`, as large as that node's mesh.
- Its surface, mass and joint are not in the file, so they are left as `Bone::new` has them.

A file is refused whole, with the node that is at fault:

- a part that is no list of triangles, or lacks normals or texture coordinates;
- a number that is not finite, or a node scaled to nothing or placed too far away for a number to tell;
- a node that is in the scene twice;
- a model bound in another pose than its bones stand in, or a vertex that more than four of them move;
- two bones of one name, whatever its case, or one that is sheared or mirrored;
- a part that is on no bone, in a model that has some;
- a hit shape that is on no bone, even in a rigid model, or a second one on a bone;
- arrays of over eight million elements in all, counted once for each node that shows them;
- a scene that draws nothing.

```rust
use xrf_error::XrfError;
use xrf_gltf::GltfFile;
use xrf_model_gltf_import::GltfModelImport;

let text = br#"{ "asset": { "version": "2.0" }, "scenes": [{ "nodes": [0] }], "nodes": [{ "name": "crate" }] }"#;
let file = GltfFile::read(text, |path| Err(XrfError::not_found(path.to_owned())))?;
let error = GltfModelImport::new(&file)?.read_meshes().unwrap_err();

assert!(error.to_string().contains("nothing to draw"));
# Ok::<(), XrfError>(())
```

## Features

`fixtures` exposes a small model to the tests of dependent crates.

## Checks

Run `cargo test --locked -p xrf-model-gltf-import` from the repository root.
