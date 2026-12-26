/// Sector posted to the scene and still held by it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PostedSector {
  pub sector: u32,
  /// Size of the packed sector, in bytes.
  pub bytes: u64,
}
