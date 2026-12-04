use xrf_game_objects::{StateDigest, StateHasher};

/// Ground pace, which sets step loudness and frequency.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WalkPace {
  /// Accel held.
  Walk,
  /// Default pace.
  #[default]
  Run,
  /// Sprinting forward.
  Sprint,
  /// Crouched, low or not.
  Crouch,
}

impl WalkPace {
  /// Returns the step power at this pace, which sets its sound's volume, as X-Ray's actor animations give it.
  pub const fn get_step_power(self) -> f32 {
    match self {
      Self::Walk => 0.25,
      Self::Run => 0.9,
      Self::Sprint => 1.3,
      Self::Crouch => 0.1,
    }
  }
}

impl StateDigest for WalkPace {
  fn digest(&self, hasher: &mut StateHasher) {
    hasher.write_tag(match self {
      Self::Walk => 0,
      Self::Run => 1,
      Self::Sprint => 2,
      Self::Crouch => 3,
    });
  }
}
