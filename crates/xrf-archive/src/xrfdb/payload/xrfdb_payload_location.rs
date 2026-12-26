use crate::volume::ArchiveEntryCoding;

/// Location and sizes of a payload written to a volume, valid only for that volume. Pass it to
/// [`crate::XrfdbVolumeWriter::write_alias`] for another entry with the same contents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct XrfdbPayloadLocation {
  /// Number of the coding in the file: 0 raw, 1 LZ4.
  pub(in crate::xrfdb) code: u8,
  pub(in crate::xrfdb) crc: u32,
  pub(in crate::xrfdb) offset: u64,
  pub(in crate::xrfdb) size_compressed: u64,
  pub(in crate::xrfdb) size_real: u64,
  /// Position of the first block in the block table, zero for a payload without blocks.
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

  /// Returns the stored size in bytes.
  pub fn get_size_compressed(&self) -> u64 {
    self.size_compressed
  }
}
