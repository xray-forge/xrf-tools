/// A sector posted to the scene and still held by it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PostedSector {
  pub sector: u32,
  /// Bytes of its pack.
  pub bytes: u64,
}
