/// Where a payload lies in its volume and what it unpacks to: a descriptor row without its name. Another entry of the
/// same contents takes the same one ([`crate::DbVolumeWriter::write_alias`]). It means nothing in another volume.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DbPayloadLocation {
  pub(super) size_real: u32,
  pub(super) size_compressed: u32,
  pub(super) crc: u32,
  /// Absolute position in the volume.
  pub(super) offset: u32,
}

impl DbPayloadLocation {
  /// A directory's row: no payload, at offset zero.
  pub(super) const DIRECTORY: Self = Self {
    size_real: 0,
    size_compressed: 0,
    crc: 0,
    offset: 0,
  };
}
