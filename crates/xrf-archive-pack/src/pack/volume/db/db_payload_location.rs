/// Where a payload lies in its volume and what it unpacks to: a descriptor row without its name.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DbPayloadLocation {
  pub(super) size_real: u32,
  pub(super) size_compressed: u32,
  pub(super) crc: u32,
  /// Absolute position in the volume.
  pub(super) offset: u32,
}
