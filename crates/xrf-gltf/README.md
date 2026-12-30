# xrf-gltf

Writes and reads binary glTF 2.0 files (`.glb`), the open format that models are edited in.

The crate knows the format and nothing of what a model means to the game. It alone depends on the `gltf` crate, whose
document types it exports as `json`.

## Write a file

`GltfBuilder` collects the document and its one buffer. Each `push_*` call stores an array and returns the accessor that
names it; nodes, meshes, skins and materials are pushed as the document's own types.

```rust
use xrf_gltf::json::validation::Checked;
use xrf_gltf::json::{Mesh, Node, mesh};
use xrf_gltf::GltfBuilder;

fn main() -> xrf_error::XrfResult {
  let mut builder = GltfBuilder::new("example");
  let positions = builder.push_positions(&[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]);
  let indices = builder.push_indices(&[0, 1, 2]);
  let mesh = builder.push(Mesh {
    extensions: None,
    extras: Default::default(),
    name: Some("triangle".into()),
    primitives: vec![mesh::Primitive {
      attributes: [(Checked::Valid(mesh::Semantic::Positions), positions)].into(),
      extensions: None,
      extras: Default::default(),
      indices: Some(indices),
      material: None,
      mode: Checked::Valid(mesh::Mode::Triangles),
      targets: None,
    }],
    weights: None,
  });
  let root = builder.push(Node {
    mesh: Some(mesh),
    ..Node::default()
  });
  let bytes = builder.into_glb(root)?;

  assert_eq!(&bytes[..4], b"glTF");

  Ok(())
}
```

- The format forbids an empty accessor and a number that is not finite. The builder does not look for either, so the
  caller must refuse them.
- The format keeps index 65535 for itself, so a list of triangles names at most 65,535 vertices. The caller sees to it.
- Arrays of clip keys that are pushed one after another share a buffer view, which keeps a file of many clips small.
- `format_uri` writes a relative path as the format wants it, with every byte outside plain names percent-encoded.

## Read a file

`GlbFile` reads a file of any tool. It refuses a document that breaks the format, and arrays kept in another file.

- `get_document` returns the document with its references followed.
- `read_numbers` returns an array as `f32`, whatever its component type and layout. It refuses a sparse array, and one
  that passes the end of the file.
- `list_embedded_images` returns the pictures in the file, each with the materials it colours.

`read_glb_document` reads the document alone, and checks no reference in it.

`GlbImageLinks` replaces pictures by references to files, and closes the gaps they leave. It works on the document's
JSON, so fields and extra data that the crate does not know stay. It refuses to change a file with data that might not
survive the move: an extension by others than the authors of the format, an extension with its own place in the buffer,
or a chunk that the format does not name.

## Checks

Run `cargo test --locked -p xrf-gltf` from the repository root.
