use crate::volume::{ArchiveEntryCoding, ArchiveFileDescriptor};

/// Encoded contents of one entry, made by [`crate::XrfdbEncoder`] and written by [`crate::XrfdbVolumeWriter`].
pub struct XrfdbPayload {
  contents: Vec<u8>,
  crc: u32,
  /// Stored blocks back to back, or `None` for a raw payload.
  coded: Option<Vec<u8>>,
  /// Stored size of each block of `coded`, in bytes.
  blocks: Vec<usize>,
}

impl XrfdbPayload {
  /// Creates a raw payload without trying to compress it.
  pub fn new_raw(contents: Vec<u8>) -> Self {
    Self {
      crc: ArchiveFileDescriptor::crc_of(&contents),
      contents,
      coded: None,
      blocks: Vec::new(),
    }
  }

  /// Creates a payload stored as `coded`, whose blocks take `blocks` bytes each.
  pub(super) fn new_coded(contents: Vec<u8>, coded: Vec<u8>, blocks: Vec<usize>) -> Self {
    Self {
      coded: Some(coded),
      blocks,
      ..Self::new_raw(contents)
    }
  }

  /// Returns the unpacked contents.
  pub fn get_contents(&self) -> &[u8] {
    &self.contents
  }

  /// Returns the bytes the volume will hold.
  pub fn get_stored(&self) -> &[u8] {
    self.coded.as_deref().unwrap_or(&self.contents)
  }

  pub fn get_coding(&self) -> ArchiveEntryCoding {
    if self.coded.is_some() {
      ArchiveEntryCoding::Lz4
    } else {
      ArchiveEntryCoding::Raw
    }
  }

  /// Returns the CRC32 of the unpacked contents.
  pub fn get_crc(&self) -> u32 {
    self.crc
  }

  pub(in crate::xrfdb) fn get_blocks(&self) -> &[usize] {
    &self.blocks
  }
}
