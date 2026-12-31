use std::borrow::Cow;

use gltf::binary::{Glb, Header};
use gltf::json::{Index, Node};
use serde_json::{Value, json};
use xrf_error::{XrfError, XrfResult};

use crate::{GltfBuilder, GltfContent, GltfFile, GltfFormat};

/// Reads a file that has none beside it.
fn read(bytes: &[u8]) -> XrfResult<GltfFile> {
  GltfFile::read(bytes, |path| Err(XrfError::not_found(String::from(path))))
}

fn create(change: impl FnOnce(&mut GltfBuilder)) -> XrfResult<Vec<u8>> {
  Ok(create_as(GltfFormat::Binary, change)?.bytes)
}

fn create_as(format: GltfFormat, change: impl FnOnce(&mut GltfBuilder)) -> XrfResult<GltfContent> {
  let mut builder: GltfBuilder = GltfBuilder::new("test");

  change(&mut builder);

  let root: Index<Node> = builder.push(Node::default());

  builder.into_content(root, format, "test")
}

fn read_all(file: &GltfFile) -> XrfResult<Vec<Vec<f32>>> {
  file
    .get_document()
    .accessors()
    .map(|it| file.read_numbers(&it))
    .collect()
}

#[test]
fn reads_the_numbers_of_arrays_back() -> XrfResult {
  let glb: Vec<u8> = create(|builder| {
    builder.push_indices(&[2, 1, 0]);
    builder.push_key_times(&[0.0, 0.5]);
    builder.push_key_rotations(&[[0, 0, -i16::MAX, i16::MAX]]);
  })?;

  assert_eq!(
    read_all(&read(&glb)?)?,
    [vec![2.0, 1.0, 0.0], vec![0.0, 0.5], vec![0.0, 0.0, -1.0, 1.0]]
  );

  Ok(())
}

#[test]
fn reads_indices_and_refuses_an_array_of_anything_else() -> XrfResult {
  let glb: Vec<u8> = create(|builder| {
    builder.push_indices(&[2, 1, u16::MAX]);
    builder.push_key_times(&[0.0]);
    builder.push_joints(&[[4, 3, 2, 1]]);
  })?;
  let file: GltfFile = read(&glb)?;
  let read: Vec<Option<Vec<u32>>> = file
    .get_document()
    .accessors()
    .map(|it| file.read_indices(&it).ok())
    .collect();

  assert_eq!(
    read,
    [Some(vec![2, 1, u32::from(u16::MAX)]), None, Some(vec![4, 3, 2, 1])]
  );

  Ok(())
}

#[test]
fn reads_indices_that_16_bits_do_not_hold() -> XrfResult {
  let indices: [u32; 3] = [0, 65_536, 70_000];
  let bytes: Vec<u8> = indices.iter().flat_map(|it| it.to_le_bytes()).collect();
  let document: Value = json!({
    "asset": { "version": "2.0" },
    "buffers": [{ "byteLength": bytes.len(), "uri": "indices.bin" }],
    "bufferViews": [{ "buffer": 0, "byteLength": bytes.len() }],
    "accessors": [{ "bufferView": 0, "componentType": 5125, "count": indices.len(), "type": "SCALAR" }],
  });
  let file: GltfFile = GltfFile::read(document.to_string().as_bytes(), |_| Ok(bytes.clone()))?;
  let read: Vec<Vec<u32>> = file
    .get_document()
    .accessors()
    .map(|it| file.read_indices(&it))
    .collect::<XrfResult<_>>()?;

  assert_eq!(read, [indices]);

  Ok(())
}

#[test]
fn reads_arrays_whose_elements_stand_between_those_of_others() -> XrfResult {
  let numbers: Vec<u8> = [1.0_f32, 2.0, 7.0, 3.0, 4.0, 8.0]
    .iter()
    .flat_map(|it| it.to_le_bytes())
    .collect();
  let document: Value = json!({
    "asset": { "version": "2.0" },
    "buffers": [{ "byteLength": 24, "uri": "test.bin" }],
    "bufferViews": [{ "buffer": 0, "byteLength": 24, "byteStride": 12 }],
    "accessors": [
      { "bufferView": 0, "componentType": 5126, "count": 2, "type": "VEC2" },
      { "bufferView": 0, "byteOffset": 8, "componentType": 5126, "count": 2, "type": "SCALAR" },
    ],
  });
  let file: GltfFile = GltfFile::read(document.to_string().as_bytes(), |_| Ok(numbers.clone()))?;

  assert_eq!(read_all(&file)?, [vec![1.0, 2.0, 3.0, 4.0], vec![7.0, 8.0]]);

  Ok(())
}

#[test]
fn refuses_an_array_that_passes_the_end_of_its_view() -> XrfResult {
  let mut glb: Vec<u8> = create(|builder| {
    builder.push_positions(&[[1.0, 2.0, 3.0]]);
  })?;
  let count: usize = glb
    .windows(9)
    .position(|it| it == b"\"count\":1")
    .expect("expect the length of the array");

  assert!(read_all(&read(&glb)?).is_ok());

  glb[count + 8] = b'2';

  assert!(read_all(&read(&glb)?).is_err());

  Ok(())
}

#[test]
fn refuses_what_is_no_gltf() {
  assert!(read(b"{}").is_err());
  assert!(read(b"glTF").is_err());
  // The length counts the header.
  assert!(read(b"glTF\x02\0\0\0\x04\0\0\0").is_err());
}

#[test]
fn refuses_names_that_lead_nowhere() {
  let documents: [Value; 3] = [
    json!({ "meshes": [{ "primitives": [{ "attributes": { "POSITION": 7 } }] }] }),
    json!({ "animations": [{
      "channels": [{ "sampler": 0, "target": { "node": 7, "path": "scale" } }],
      "samplers": [{ "input": 0, "output": 0 }],
    }] }),
    json!({ "animations": [{
      "channels": [{ "sampler": 0, "target": { "node": 0, "path": "colour" } }],
      "samplers": [{ "input": 0, "output": 0 }],
    }] }),
  ];

  for mut document in documents {
    document["asset"] = json!({ "version": "2.0" });
    document["nodes"] = json!([{}]);
    document["accessors"] = json!([{ "componentType": 5126, "count": 1, "type": "SCALAR" }]);

    let glb: Vec<u8> = Glb {
      header: Header {
        magic: *b"glTF",
        version: 2,
        length: 0,
      },
      json: Cow::Owned(document.to_string().into_bytes()),
      bin: None,
    }
    .to_vec()
    .expect("expect a file");

    assert!(read(&glb).is_err(), "{document}");
  }
}

#[test]
fn reads_a_text_with_the_arrays_beside_it_and_no_others() -> XrfResult {
  let GltfContent { bytes, buffer } = create_as(GltfFormat::Text, |builder| {
    builder.push_key_times(&[0.0, 0.5]);
  })?;
  let buffer: Vec<u8> = buffer.expect("expect arrays").bytes;
  let file: GltfFile = GltfFile::read(&bytes, |path| {
    assert_eq!(path, "test.bin");

    Ok(buffer.clone())
  })?;

  assert_eq!(read_all(&file)?, [[0.0, 0.5]]);
  assert!(read(&bytes).is_err());

  for uri in [
    "../test.bin",
    "a/../../test.bin",
    "%2E%2E/test.bin",
    "data:;base64,AAAA",
    "/etc/hosts",
    "%2Fetc%2Fhosts",
  ] {
    let text: String = String::from_utf8_lossy(&bytes).replace("test.bin", uri);

    assert!(
      GltfFile::read(text.as_bytes(), |_| Ok(buffer.clone())).is_err(),
      "{uri}"
    );
  }

  Ok(())
}
