use gltf::binary::Glb;
use gltf::json::{Index, Node, Root};
use xrf_error::XrfResult;

use crate::{GltfBufferFile, GltfBuilder, GltfContent, GltfFormat};

fn read(bytes: &[u8]) -> (Root, Vec<u8>) {
  let file: Glb<'_> = Glb::from_slice(bytes).expect("expect a well-formed container");

  (
    serde_json::from_slice(&file.json).expect("expect a glTF document"),
    file.bin.map(|it| it.into_owned()).unwrap_or_default(),
  )
}

#[test]
fn lays_arrays_out_on_four_byte_boundaries_with_the_bounds_of_positions() -> XrfResult {
  let mut builder: GltfBuilder = GltfBuilder::new("test");

  // Three indices take six bytes, so the positions after them start at eight.
  builder.push_indices(&[2, 1, 0]);
  builder.push_positions(&[[1.0, -2.0, 3.0], [-4.0, 5.0, 0.5]]);

  let root: Index<Node> = builder.push(Node::default());
  let (document, buffer) = read(&builder.into_content(root, GltfFormat::Binary, "test")?.bytes);

  assert_eq!(buffer[..6], [2, 0, 1, 0, 0, 0]);
  assert_eq!(buffer[8..12], 1.0f32.to_le_bytes());
  assert_eq!(document.buffer_views[1].byte_offset.map(|it| it.0), Some(8));
  assert_eq!(document.accessors[1].count.0, 2);
  assert_eq!(document.accessors[1].min, Some(serde_json::json!([-4.0, -2.0, 0.5])));
  assert_eq!(document.accessors[1].max, Some(serde_json::json!([1.0, 5.0, 3.0])));
  assert_eq!(document.asset.generator.as_deref(), Some("test"));

  Ok(())
}

#[test]
fn writes_a_document_without_arrays_and_without_a_buffer() -> XrfResult {
  let mut builder: GltfBuilder = GltfBuilder::new("test");
  let root: Index<Node> = builder.push(Node::default());
  let (document, buffer) = read(&builder.into_content(root, GltfFormat::Binary, "test")?.bytes);

  assert!(document.buffers.is_empty());
  assert!(buffer.is_empty());
  assert_eq!(document.scenes[0].nodes.len(), 1);

  Ok(())
}

#[test]
fn keeps_the_keys_of_clips_in_one_view_apart_from_all_other_arrays() -> XrfResult {
  let mut builder: GltfBuilder = GltfBuilder::new("test");

  builder.push_indices(&[0, 1, 2]);
  builder.push_inverse_bind_matrices(&[[0.0; 16]]);
  builder.push_key_times(&[0.0, 0.5]);
  builder.push_key_rotations(&[[0, 0, 0, i16::MAX]]);
  builder.push_key_translations(&[[1.0, 2.0, 3.0]]);
  builder.push_indices(&[2, 1, 0]);

  let root: Index<Node> = builder.push(Node::default());
  let (document, buffer) = read(&builder.into_content(root, GltfFormat::Binary, "test")?.bytes);
  let views: Vec<(Option<u64>, u64)> = document
    .buffer_views
    .iter()
    .map(|it| (it.byte_offset.map(|it| it.0), it.byte_length.0))
    .collect();

  assert_eq!(views, [(Some(0), 6), (Some(8), 64), (Some(72), 28), (Some(100), 6)]);
  assert_eq!(
    document
      .accessors
      .iter()
      .map(|it| (
        it.buffer_view.map(|it| it.value()),
        it.byte_offset.map(|it| it.0),
        it.normalized
      ))
      .collect::<Vec<(Option<usize>, Option<u64>, bool)>>(),
    [
      (Some(0), None, false),
      (Some(1), None, false),
      (Some(2), None, false),
      (Some(2), Some(8), true),
      (Some(2), Some(16), false),
      (Some(3), None, false),
    ]
  );
  assert_eq!(document.accessors[2].min, Some(serde_json::json!([0.0])));
  assert_eq!(document.accessors[2].max, Some(serde_json::json!([0.5])));
  assert_eq!(buffer[88..92], 1.0f32.to_le_bytes());

  Ok(())
}

#[test]
fn writes_a_text_with_its_arrays_in_a_file_beside_it() -> XrfResult {
  let mut builder: GltfBuilder = GltfBuilder::new("test");

  builder.push_key_times(&[0.0, 0.5]);

  let root: Index<Node> = builder.push(Node::default());
  let GltfContent { bytes, buffer } = builder.into_content(root, GltfFormat::Text, "gun 1")?;
  let document: Root = serde_json::from_slice(&bytes).expect("expect a glTF document");

  assert!(bytes.starts_with(b"{\n") && bytes.ends_with(b"}\n"));
  assert_eq!(document.buffers[0].uri.as_deref(), Some("gun%201.bin"));
  assert_eq!(
    buffer,
    Some(GltfBufferFile {
      path: String::from("gun 1.bin"),
      bytes: [0.0f32.to_le_bytes(), 0.5f32.to_le_bytes()].concat(),
    })
  );

  Ok(())
}
