/// Where one geometry of a staged sector sits in its staging buffer: the bytes its vertex words and its indices start
/// at.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct StaticStagedRange {
  pub words: u64,
  pub indices: u64,
}
