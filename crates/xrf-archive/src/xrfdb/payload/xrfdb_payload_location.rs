use crate::volume::ArchiveEntryCoding;

/// Where a payload lies in its volume and what it unpacks to: a row of the file list without its name. Another entry of
/// the same contents takes the same one ([`crate::XrfdbVolumeWriter::write_alias`]). It means nothing in another
/// volume.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct XrfdbPayloadLocation {
  /// The coding's number in the file.
  pub(in crate::xrfdb) code: u8,
  pub(in crate::xrfdb) crc: u32,
  pub(in crate::xrfdb) offset: u64,
  pub(in crate::xrfdb) size_compressed: u64,
  pub(in crate::xrfdb) size_real: u64,
  /// Position of the payload's first block, zero for one that has none.
  pub(in crate::xrfdb) first_block: u32,
}

impl XrfdbPayloadLocation {
  pub(in crate::xrfdb) const CODE_RAW: u8 = 0;
  pub(in crate::xrfdb) const CODE_LZ4: u8 = 1;

  pub fn get_coding(&self) -> ArchiveEntryCoding {
    match self.code {
      Self::CODE_RAW => ArchiveEntryCoding::Raw,
      Self::CODE_LZ4 => ArchiveEntryCoding::Lz4,
      code => ArchiveEntryCoding::Unknown(code),
    }
  }

  /// Bytes the payload takes in its volume.
  pub fn get_size_compressed(&self) -> u64 {
    self.size_compressed
  }
}
