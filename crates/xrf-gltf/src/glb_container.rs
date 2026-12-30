use gltf::binary::Glb;
use xrf_error::{XrfError, XrfResult};

/// Container of a `.glb`, split into its chunks.
pub(crate) struct GlbContainer<'a> {
  pub(crate) glb: Glb<'a>,
  /// Whether chunks follow that the format does not name.
  pub(crate) has_more: bool,
}

impl<'a> GlbContainer<'a> {
  const HEADER_SIZE: usize = 12;
  const CHUNK_HEADER_SIZE: usize = 8;

  /// Splits the bytes of a file.
  ///
  /// # Errors
  ///
  /// Returns an error when they are no `.glb`.
  pub(crate) fn read(bytes: &'a [u8]) -> XrfResult<Self> {
    let length: usize = bytes
      .get(8..Self::HEADER_SIZE)
      .filter(|_| bytes.starts_with(b"glTF"))
      .and_then(|it| it.try_into().ok())
      .map(|it| u32::from_le_bytes(it) as usize)
      // The `gltf` crate subtracts the header from the length unchecked.
      .filter(|it| *it >= Self::HEADER_SIZE)
      .ok_or_else(|| XrfError::invalid("Not a .glb file"))?;
    let glb: Glb<'a> =
      Glb::from_slice(bytes).map_err(|error| XrfError::invalid(format!("Not a .glb file: {error}")))?;
    let known: usize = Self::HEADER_SIZE
      + Self::CHUNK_HEADER_SIZE
      + glb.json.len()
      + glb.bin.as_ref().map_or(0, |it| Self::CHUNK_HEADER_SIZE + it.len());

    Ok(Self {
      has_more: known < length,
      glb,
    })
  }
}
