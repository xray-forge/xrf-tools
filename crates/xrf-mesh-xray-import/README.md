# xrf-mesh-xray-import

Reads the geometry of X-Ray's OGF files into the meshes of [xrf-mesh](../xrf-mesh/README.md), so what packs and draws
them knows no X-Ray vertex.

- `XrayMeshImport::list_parts` gives the parts of a model: the children of a skeleton, or the file itself.
- `XrayMeshImport::read_skinned` reads a part whose vertices are bound to bones, with its authored tangents. Vertices of
  a model without bones come out rigid.
- `XrayMeshImport::read_static` reads a part of a rigid object, with its first set of texture coordinates. The format
  stores no tangents.
- The detail table of a progressive part becomes the mesh's detail levels, as stored. A part of that kind without a table
  is refused, since its indices hold every level at once.

A part that gives no mesh returns an `XrayMeshError`: `Unsupported` for a form that is not read, `Malformed` for one that
contradicts itself. Indices, detail levels and the lengths of the lists are left to packing.

## Names of materials

X-Ray gives a surface a texture and a shader. `XrayMaterialName` joins them into the one name a mesh carries, the same
that [xrf-model-xray-import](../xrf-model-xray-import/README.md) writes into glTF in lower case, and takes such a name
apart again:

```rust
use xrf_mesh_xray_import::XrayMaterialName;

let name = XrayMaterialName {
  texture: "wpn\\wpn_ak74".into(),
  shader: "models\\model".into(),
};

assert_eq!(name.to_string(), "wpn\\wpn_ak74\\models.model");
assert_eq!(XrayMaterialName::from("wpn\\wpn_ak74\\models.model"), name);
```

A shader whose own name holds a dot does not survive this. None of the shipped models has one.

## Checks

Run `cargo test --locked -p xrf-mesh-xray-import` from the repository root.
