/// Start and looping of a stream.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SoundStreamStart {
  /// Source frame of the first sample, clamped to the sound's length.
  pub frame: u64,
  pub is_looped: bool,
}
