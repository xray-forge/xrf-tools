# xrf-gltf

Writes and reads glTF 2.0 files, the open format that models are edited in. `GltfFormat` names its two forms: `.glb`,
one file with everything, and `.gltf`, a text with its arrays in a `.bin` file beside it.

The crate knows the format and nothing of what a model means to the game. It alone depends on the `gltf` crate, whose
document types it exports as `json`.

## Write a file

`GltfBuilder` collects the document and its one buffer. Each `push_*` call stores an array and returns the accessor that
names it; nodes, meshes, skins and materials are pushed as the document's own types.

```rust
use xrf_gltf::json::validation::Checked;
use xrf_gltf::json::{Mesh, Node, mesh};
use xrf_gltf::{GltfBuilder, GltfFormat};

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
  let content = builder.into_content(root, GltfFormat::Binary, "triangle")?;

  assert_eq!(&content.bytes[..4], b"glTF");
  assert!(content.buffer.is_none());

  Ok(())
}
```

- The format forbids an empty accessor and a number that is not finite. The builder does not look for either, so the
  caller must refuse them.
- `push_indices` writes 16-bit indices, of which the format keeps 65535 for itself. So a list of triangles written by it
  names at most 65,535 vertices, and the caller sees to it. `read_indices` has no such limit.
- Arrays of clip keys that are pushed one after another share a buffer view, which keeps a file of many clips small.
- `into_content` returns the file, and for a `.gltf` the file of arrays to write beside it.
- `format_uri` writes a relative path as the format wants it, with every byte outside plain names percent-encoded.
  `parse_uri` reads one back.

## Read a file

`GltfFile` reads a file of any tool and either form. The caller reads the file that the arrays of a `.gltf` are in, by
the path it is given. A document that breaks the format is refused. So are arrays in several files, in the text itself,
or outside the directory of the glTF file.

- `get_document` returns the document with its references followed.
- `check_array` tells whether an array can be read, without reading it.
- `read_numbers` returns an array as `f32`, whatever its component type and layout. It refuses a sparse array, and one
  that passes the end of the file.
- `read_indices` returns the vertices or the bones that an array names, as whole numbers.
- `find_image` tells where the picture of an image is, and `list_images` returns them all with the materials they
  colour.

`read_gltf_document` reads the document alone, and checks no reference in it.

`GltfImageLinks` replaces pictures by references to files, and closes the gaps they leave in the arrays. It works on the
document's JSON, so fields and extra data that the crate does not know stay. It refuses to change a file with data that
might not survive the move: an extension by others than the authors of the format, an extension with its own place in
the buffer, or a chunk that the format does not name.

## Checks

Run `cargo test --locked -p xrf-gltf` from the repository root.
