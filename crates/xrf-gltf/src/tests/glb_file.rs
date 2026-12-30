use std::borrow::Cow;

use gltf::binary::{Glb, Header};
use gltf::json::{Index, Node};
use serde_json::{Value, json};
use xrf_error::XrfResult;

use crate::{GlbFile, GltfBuilder};

fn create(change: impl FnOnce(&mut GltfBuilder)) -> XrfResult<Vec<u8>> {
  let mut builder: GltfBuilder = GltfBuilder::new("test");

  change(&mut builder);

  let root: Index<Node> = builder.push(Node::default());

  builder.into_glb(root)
}

fn read_all(file: &GlbFile) -> XrfResult<Vec<Vec<f32>>> {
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
    read_all(&GlbFile::read(&glb)?)?,
    [vec![2.0, 1.0, 0.0], vec![0.0, 0.5], vec![0.0, 0.0, -1.0, 1.0]]
  );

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

  assert!(read_all(&GlbFile::read(&glb)?).is_ok());

  glb[count + 8] = b'2';

  assert!(read_all(&GlbFile::read(&glb)?).is_err());

  Ok(())
}

#[test]
fn refuses_what_is_no_glb() {
  assert!(GlbFile::read(b"{}").is_err());
  assert!(GlbFile::read(b"glTF").is_err());
  // The length counts the header.
  assert!(GlbFile::read(b"glTF\x02\0\0\0\x04\0\0\0").is_err());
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

    assert!(GlbFile::read(&glb).is_err(), "{document}");
  }
}
