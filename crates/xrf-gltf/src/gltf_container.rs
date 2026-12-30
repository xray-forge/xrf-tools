use std::borrow::Cow;

use gltf::binary::Glb;
use gltf::json::Root;
use xrf_error::{XrfError, XrfResult};

use crate::gltf_format::GltfFormat;
use crate::gltf_uri::parse_uri;

/// Document of a glTF file of either form, and the chunks beside it.
pub(crate) struct GltfContainer<'a> {
  pub(crate) format: GltfFormat,
  /// JSON of the document.
  pub(crate) json: Cow<'a, [u8]>,
  /// Document, whose references are not checked.
  pub(crate) root: Root,
  /// Arrays that the file holds itself.
  pub(crate) binary: Option<Cow<'a, [u8]>>,
  /// Whether chunks follow that the format does not name.
  pub(crate) has_more: bool,
}

impl<'a> GltfContainer<'a> {
  const HEADER_SIZE: usize = 12;
  const CHUNK_HEADER_SIZE: usize = 8;
  const MAGIC: &'static [u8] = b"glTF";

  /// Splits the bytes of a file, a `.glb` by its first bytes and a `.gltf` otherwise.
  ///
  /// # Errors
  ///
  /// Returns an error when they are neither.
  pub(crate) fn read(bytes: &'a [u8]) -> XrfResult<Self> {
    if !bytes.starts_with(Self::MAGIC) {
      return Ok(Self {
        format: GltfFormat::Text,
        json: Cow::Borrowed(bytes),
        root: Self::read_root(bytes)?,
        binary: None,
        has_more: false,
      });
    }

    let length: usize = bytes
      .get(8..Self::HEADER_SIZE)
      .and_then(|it| it.try_into().ok())
      .map(|it| u32::from_le_bytes(it) as usize)
      // The `gltf` crate subtracts the header from the length unchecked.
      .filter(|it| *it >= Self::HEADER_SIZE)
      .ok_or_else(|| XrfError::invalid("The .glb file is cut off"))?;
    let glb: Glb<'a> =
      Glb::from_slice(bytes).map_err(|error| XrfError::invalid(format!("The .glb file does not read: {error}")))?;
    let known: usize = Self::HEADER_SIZE
      + Self::CHUNK_HEADER_SIZE
      + glb.json.len()
      + glb.bin.as_ref().map_or(0, |it| Self::CHUNK_HEADER_SIZE + it.len());

    Ok(Self {
      format: GltfFormat::Binary,
      root: Self::read_root(&glb.json)?,
      json: glb.json,
      binary: glb.bin,
      has_more: known < length,
    })
  }

  /// Returns the path of the file beside this one that holds the arrays, or `None` when they are in it or there are none.
  ///
  /// # Errors
  ///
  /// Returns an error when there are several buffers, or the one has no place in this file or below its directory.
  pub(crate) fn find_buffer_path(&self) -> XrfResult<Option<String>> {
    let Some(buffer) = self.root.buffers.first() else {
      return Ok(None);
    };

    if self.root.buffers.len() > 1 {
      return Err(XrfError::invalid("The glTF file keeps its arrays in several files"));
    }

    match &buffer.uri {
      Some(uri) => parse_uri(uri)
        .filter(|it| !it.split(['/', '\\']).any(|it| it == ".."))
        .map(Some)
        .ok_or_else(|| XrfError::invalid("The glTF file does not keep its arrays in a file beside it")),
      None if self.format == GltfFormat::Text => Err(XrfError::invalid("The .gltf file names no file with its arrays")),
      None => Ok(None),
    }
  }

  fn read_root(json: &[u8]) -> XrfResult<Root> {
    Root::from_slice(json).map_err(|error| XrfError::invalid(format!("The glTF document does not read: {error}")))
  }
}
