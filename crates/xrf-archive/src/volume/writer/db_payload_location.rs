/// Location and sizes of a payload written to a volume, valid only for that volume. Pass it to
/// [`crate::DbVolumeWriter::write_alias`] for another entry with the same contents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DbPayloadLocation {
  pub(super) size_real: u32,
  pub(super) size_compressed: u32,
  pub(super) crc: u32,
  /// Offset from the start of the volume, in bytes.
  pub(super) offset: u32,
}

impl DbPayloadLocation {
  /// Location of a directory row: no payload, at offset zero.
  pub(super) const DIRECTORY: Self = Self {
    size_real: 0,
    size_compressed: 0,
    crc: 0,
    offset: 0,
  };
}
