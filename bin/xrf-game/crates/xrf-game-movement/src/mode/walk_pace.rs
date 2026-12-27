use xrf_game_serialization::StateSerialize;

/// Ground pace, which sets the loudness and frequency of steps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, StateSerialize)]
pub enum WalkPace {
  /// Walking, with accelerate held.
  #[state(tag = 0)]
  Walk,
  /// Running, the default.
  #[state(tag = 1)]
  #[default]
  Run,
  /// Sprinting forward.
  #[state(tag = 2)]
  Sprint,
  /// Crouched, low or not.
  #[state(tag = 3)]
  Crouch,
}

impl WalkPace {
  /// Returns the step power at this pace, which sets the sound's volume, from X-Ray's actor animations.
  pub const fn get_step_power(self) -> f32 {
    match self {
      Self::Walk => 0.25,
      Self::Run => 0.9,
      Self::Sprint => 1.3,
      Self::Crouch => 0.1,
    }
  }
}
