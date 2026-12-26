/// Engine whose voice allocation a scene follows (`src/xrSound` in each). The acoustics are the same for both.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AudioEngineProfile {
  #[default]
  Vanilla,
  Extended,
}

impl AudioEngineProfile {
  /// Returns the default of `snd_targets`: the number of voices heard at once, while the rest are only simulated.
  pub fn get_targets(self) -> usize {
    match self {
      Self::Vanilla => 32,
      Self::Extended => 1024,
    }
  }
}
