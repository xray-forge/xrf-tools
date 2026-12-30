use std::borrow::Cow;

use gltf::binary::{Glb, Header};
use serde::Serialize;
use xrf_error::{XrfError, XrfResult};

use crate::gltf_buffer_file::GltfBufferFile;
use crate::gltf_format::GltfFormat;

/// Content of a glTF file to write.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GltfContent {
  pub bytes: Vec<u8>,
  /// File to write beside it, or `None` when it needs none or the one that is there stays right.
  pub buffer: Option<GltfBufferFile>,
}

impl GltfContent {
  /// Writes `document`, with `buffer` inside the file when it is given.
  ///
  /// # Errors
  ///
  /// Returns an error when the document does not serialize, the file would pass the format's 4 GiB, or a text is to hold
  /// a buffer.
  pub(crate) fn write(document: &impl Serialize, buffer: Option<Vec<u8>>, format: GltfFormat) -> XrfResult<Self> {
    let refuse = |error: serde_json::Error| XrfError::invalid(format!("The glTF document does not write: {error}"));

    if format == GltfFormat::Text {
      if buffer.is_some() {
        return Err(XrfError::invalid("A .gltf file cannot hold its arrays"));
      }

      let mut bytes: Vec<u8> = serde_json::to_vec_pretty(document).map_err(refuse)?;

      bytes.push(b'\n');

      return Ok(Self { bytes, buffer: None });
    }

    let json: Vec<u8> = serde_json::to_vec(document).map_err(refuse)?;

    // The container stores its length in 32 bits; what it adds to the two chunks is under 64 bytes.
    if u32::try_from(json.len() + buffer.as_ref().map_or(0, Vec::len) + 64).is_err() {
      return Err(XrfError::invalid("A .glb file cannot hold more than 4 GiB"));
    }

    let bytes: Vec<u8> = Glb {
      header: Header {
        magic: *b"glTF",
        version: 2,
        // The writer counts it.
        length: 0,
      },
      json: Cow::Owned(json),
      bin: buffer.map(Cow::Owned),
    }
    .to_vec()
    .map_err(|error| XrfError::invalid(format!("The .glb file does not write: {error}")))?;

    Ok(Self { bytes, buffer: None })
  }
}
