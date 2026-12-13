use xrf_game_objects::Archived;

/// Ground pace, which sets step loudness and frequency.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Archived)]
pub enum WalkPace {
  /// Accel held.
  #[archived(tag = 0)]
  Walk,
  /// Default pace.
  #[archived(tag = 1)]
  #[default]
  Run,
  /// Sprinting forward.
  #[archived(tag = 2)]
  Sprint,
  /// Crouched, low or not.
  #[archived(tag = 3)]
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
