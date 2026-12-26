/// Position in an emitter's sound at one moment, in source frames.
pub(crate) struct EmitterPosition {
  pub(crate) frame: u64,
  pub(crate) frames: u64,
  pub(crate) sample_rate: u32,
}
