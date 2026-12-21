/// Whose voice allocation a scene follows: the vanilla engine's or the extended engine's (`src/xrSound` in
/// each). The acoustics are the same for both.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AudioEngineProfile {
  #[default]
  Vanilla,
  Extended,
}

impl AudioEngineProfile {
  /// `snd_targets` at its default: the voices realized at once, the rest simulated.
  pub fn get_targets(self) -> usize {
    match self {
      Self::Vanilla => 32,
      Self::Extended => 1024,
    }
  }
}
