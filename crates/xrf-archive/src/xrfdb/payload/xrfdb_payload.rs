use crate::volume::{ArchiveEntryCoding, ArchiveFileDescriptor};

/// One entry's contents as an `.xrfdb` volume will store them, everything about it that does not depend on where it
/// lands. [`crate::XrfdbEncoder`] makes one on any worker and [`crate::XrfdbVolumeWriter`] writes it.
pub struct XrfdbPayload {
  contents: Vec<u8>,
  crc: u32,
  /// The blocks back to back, where compressing paid.
  coded: Option<Vec<u8>>,
  /// Bytes each block of `coded` takes.
  blocks: Vec<usize>,
}

impl XrfdbPayload {
  /// `contents` to be stored as they are, for a file known not to shrink.
  pub fn new_raw(contents: Vec<u8>) -> Self {
    Self {
      crc: ArchiveFileDescriptor::crc_of(&contents),
      contents,
      coded: None,
      blocks: Vec::new(),
    }
  }

  /// `contents` to be stored as `coded`, whose blocks take `blocks` bytes each.
  pub(super) fn new_coded(contents: Vec<u8>, coded: Vec<u8>, blocks: Vec<usize>) -> Self {
    Self {
      coded: Some(coded),
      blocks,
      ..Self::new_raw(contents)
    }
  }

  /// The contents as read, which another entry's are compared against to store both once.
  pub fn get_contents(&self) -> &[u8] {
    &self.contents
  }

  /// The bytes the volume will hold.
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

  /// CRC32 of the contents.
  pub fn get_crc(&self) -> u32 {
    self.crc
  }

  pub(in crate::xrfdb) fn get_blocks(&self) -> &[usize] {
    &self.blocks
  }
}
