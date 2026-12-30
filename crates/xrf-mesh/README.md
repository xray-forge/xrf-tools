# xrf-mesh

Meshes as the game holds them, whatever file they come from. The crate knows no file format:
[xrf-mesh-xray-import](../xrf-mesh-xray-import/README.md) fills its types from X-Ray's files, and
[xrf-visual](../xrf-visual/README.md) packs them for the renderer.

A `Mesh` is one surface with one material, so a model is a list of them.

- `material` is the name of the material, not what it looks like. `xrf-visual` finds a texture and a shader in it, as
  `<texture>\<shader>`.
- `tangents` are the authored ones. A mesh without them has them derived from its `uvs` when it is packed.
- `skin` binds each vertex to at most four bones, numbered as in the skeleton of the model. A mesh without one is rigid.
- `detail_levels` are ranges of `indices`, finest first. A mesh without any has one level, all of its triangles.

Positions are in metres in the game's own space, the one [xrf-skeleton](../xrf-skeleton/README.md) uses: left-handed,
with Y up and Z ahead. Triangles run clockwise when seen from outside, and texture rows start at the top.

Nothing here checks that the lists of a mesh agree. Packing does, and tells what is wrong with a mesh it leaves out.

The `Mesh` of [xrf-geometry](../xrf-geometry/README.md) is another type: the one its algorithms cut, order and simplify.

```rust
use xrf_mesh::{Mesh, MeshSkin};

let triangle = Mesh {
  material: Some("wood\\wood_planks\\models.model".into()),
  positions: vec![[0.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]],
  normals: vec![[0.0, 0.0, -1.0]; 3],
  uvs: vec![[0.0, 1.0], [0.0, 0.0], [1.0, 1.0]],
  // Every vertex follows bone 2 alone.
  skin: Some(MeshSkin {
    bones: vec![[2, 0, 0, 0]; 3],
    weights: vec![[1.0, 0.0, 0.0, 0.0]; 3],
  }),
  indices: vec![0, 1, 2],
  ..Mesh::default()
};

assert!(triangle.tangents.is_none());
assert!(triangle.detail_levels.is_empty());
```

## Checks

Run `cargo test --locked -p xrf-mesh` from the repository root.
