use std::borrow::Cow;

use gltf::binary::{Glb, Header};
use serde_json::{Value, json};
use xrf_error::{XrfError, XrfResult};

use crate::{GltfBufferFile, GltfContent, GltfFile, GltfImage, GltfImageLinks, GltfImageSource};

/// Reads no file beside one.
fn refuse(path: &str) -> XrfResult<Vec<u8>> {
  Err(XrfError::not_found(String::from(path)))
}

/// Renders a file with three views of four bytes: a picture, an array, and a picture beside a reference.
fn render() -> Vec<u8> {
  render_with(|_| {})
}

/// Renders the same file with a changed document.
fn render_with(change: impl FnOnce(&mut Value)) -> Vec<u8> {
  let mut document: Value = json!({
    "asset": { "version": "2.0" },
    "buffers": [{ "byteLength": 12 }],
    "bufferViews": [
      { "buffer": 0, "byteLength": 4 },
      { "buffer": 0, "byteOffset": 4, "byteLength": 4 },
      { "buffer": 0, "byteOffset": 8, "byteLength": 4 },
    ],
    "accessors": [{ "bufferView": 1, "componentType": 5126, "count": 1, "type": "SCALAR" }],
    "images": [
      { "bufferView": 0, "mimeType": "image/png" },
      { "bufferView": 2, "mimeType": "image/png", "uri": "kept.dds" },
    ],
    "textures": [{ "source": 0 }],
    "materials": [{ "name": "gun", "pbrMetallicRoughness": { "baseColorTexture": { "index": 0 } } }],
    "extras": { "bufferView": 1 },
  });

  change(&mut document);

  Glb {
    header: Header {
      magic: *b"glTF",
      version: 2,
      length: 0,
    },
    json: Cow::Owned(document.to_string().into_bytes()),
    bin: Some(Cow::Owned([*b"ONE.", 1.5f32.to_le_bytes(), *b"TWO."].concat())),
  }
  .to_vec()
  .expect("expect a file")
}

fn read(glb: &[u8]) -> (Value, Vec<u8>) {
  let file: Glb<'_> = Glb::from_slice(glb).expect("expect a well-formed container");

  (
    serde_json::from_slice(&file.json).expect("expect a document"),
    file.bin.map(|it| it.into_owned()).unwrap_or_default(),
  )
}

#[test]
fn lists_images_with_where_their_pictures_are() -> XrfResult {
  let glb: Vec<u8> = render_with(|document| {
    document["images"]
      .as_array_mut()
      .expect("expect images")
      .push(json!({ "uri": "data:image/png;base64,AAAA" }));
  });

  assert_eq!(
    GltfFile::read(&glb, refuse)?.list_images()?,
    [
      GltfImage {
        index: 0,
        source: GltfImageSource::Buffer(b"ONE."),
        materials: vec!["gun"],
      },
      GltfImage {
        index: 1,
        source: GltfImageSource::File(String::from("kept.dds")),
        materials: Vec::new(),
      },
      GltfImage {
        index: 2,
        source: GltfImageSource::Text("data:image/png;base64,AAAA"),
        materials: Vec::new(),
      },
    ]
  );

  Ok(())
}

#[test]
fn replaces_pictures_by_references_and_closes_the_gaps() -> XrfResult {
  let mut links: GltfImageLinks = GltfImageLinks::default();

  links.insert(0, String::from("gun.dds"));

  let linked: Vec<u8> = links.apply(&render(), refuse)?.expect("expect a change").bytes;
  let (document, buffer) = read(&linked);

  assert_eq!(
    document["images"],
    json!([{ "uri": "gun.dds" }, { "bufferView": 1, "mimeType": "image/png", "uri": "kept.dds" }])
  );
  assert_eq!(
    document["bufferViews"],
    json!([
      { "buffer": 0, "byteOffset": 0, "byteLength": 4 },
      { "buffer": 0, "byteOffset": 4, "byteLength": 4 },
    ])
  );
  assert_eq!(document["accessors"][0]["bufferView"], 0);
  assert_eq!(document["extras"], json!({ "bufferView": 1 }));
  assert_eq!(document["buffers"][0]["byteLength"], 8);
  assert_eq!(buffer, [1.5f32.to_le_bytes(), *b"TWO."].concat());

  let file: GltfFile = GltfFile::read(&linked, refuse)?;
  let array = file.get_document().accessors().next().expect("expect the array");

  assert_eq!(file.read_numbers(&array)?, [1.5]);
  assert_eq!(links.apply(&linked, refuse)?, None);

  Ok(())
}

#[test]
fn keeps_the_bytes_of_a_picture_that_another_image_shares() -> XrfResult {
  let glb: Vec<u8> =
    render_with(|document| document["images"][1] = json!({ "bufferView": 0, "mimeType": "image/png" }));
  let mut links: GltfImageLinks = GltfImageLinks::default();

  links.insert(0, String::from("gun.dds"));

  let (document, buffer) = read(&links.apply(&glb, refuse)?.expect("expect a change").bytes);

  assert_eq!(document["images"][0], json!({ "uri": "gun.dds" }));
  assert_eq!(document["images"][1]["bufferView"], 0);
  assert!(buffer.starts_with(b"ONE."));

  Ok(())
}

#[test]
fn refuses_to_change_a_file_whose_data_may_not_survive() {
  let mut links: GltfImageLinks = GltfImageLinks::default();

  links.insert(0, String::from("gun.dds"));

  let mut chunk: Vec<u8> = render();

  chunk.extend([&4u32.to_le_bytes()[..], b"MORE", b"data"].concat());

  let length: u32 = chunk.len() as u32;

  chunk[8..12].copy_from_slice(&length.to_le_bytes());

  let files: [(&str, Vec<u8>); 4] = [
    ("a chunk", chunk),
    (
      "a foreign extension",
      render_with(|document| document["extensionsUsed"] = json!(["EXT_structural_metadata"])),
    ),
    (
      "a range of an extension",
      render_with(|document| {
        document["extensionsUsed"] = json!(["KHR_meshopt_compression"]);
        document["bufferViews"][1]["extensions"] =
          json!({ "KHR_meshopt_compression": { "buffer": 0, "byteOffset": 8, "byteLength": 4 } });
      }),
    ),
    (
      "views that overlap",
      render_with(|document| {
        let view: Value = json!({ "buffer": 0, "byteLength": 12 });

        document["bufferViews"]
          .as_array_mut()
          .expect("expect views")
          .extend([view.clone(), view]);
      }),
    ),
  ];

  for (name, glb) in files {
    assert!(GltfFile::read(&glb, refuse).is_ok(), "{name}");
    assert!(links.apply(&glb, refuse).is_err(), "{name}");
    assert_eq!(GltfImageLinks::default().apply(&glb, refuse).ok(), Some(None), "{name}");
  }
}

#[test]
fn changes_the_references_of_a_text_and_its_arrays_only_when_they_hold_a_picture() -> XrfResult {
  let (mut document, buffer) = read(&render());

  document["buffers"][0]["uri"] = json!("a.bin");

  let text: Vec<u8> = document.to_string().into_bytes();
  let read_beside = |_: &str| Ok(buffer.clone());
  let link = |index: usize| -> XrfResult<GltfContent> {
    let mut links: GltfImageLinks = GltfImageLinks::default();

    links.insert(index, String::from("gun.dds"));

    Ok(links.apply(&text, read_beside)?.expect("expect a change"))
  };
  let beside: GltfContent = link(1)?;

  assert_eq!(beside.buffer, None);
  assert_eq!(
    serde_json::from_slice::<Value>(&beside.bytes).expect("expect a document")["images"][1]["uri"],
    "gun.dds"
  );
  assert_eq!(
    link(0)?.buffer,
    Some(GltfBufferFile {
      path: String::from("a.bin"),
      bytes: [1.5f32.to_le_bytes(), *b"TWO."].concat(),
    })
  );

  Ok(())
}
