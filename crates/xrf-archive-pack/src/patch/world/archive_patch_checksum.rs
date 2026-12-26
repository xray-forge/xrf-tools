/// Checksum of an entry on one side, and whether its payload was read to get it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ArchivePatchChecksum {
  /// Checksum recorded in an archive's name table.
  Recorded(u32),
  /// Checksum computed from the whole payload, because the source records none.
  Hashed(u32),
}

impl ArchivePatchChecksum {
  /// Returns the checksum, however it was obtained.
  pub(crate) const fn get_value(self) -> u32 {
    match self {
      Self::Recorded(crc) | Self::Hashed(crc) => crc,
    }
  }

  /// Returns whether the payload was read to compute the checksum.
  pub(crate) const fn is_hashed(self) -> bool {
    matches!(self, Self::Hashed(_))
  }
}
