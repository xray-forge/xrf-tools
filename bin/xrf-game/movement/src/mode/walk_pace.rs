use xrf_game_objects::{StateDigest, StateHasher};

/// How the actor moves along the ground, which sets how loud and how often its steps are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WalkPace {
  /// Accel held.
  Walk,
  /// The default.
  #[default]
  Run,
  /// Sprint toggled on, running forward.
  Sprint,
  /// Crouched, low or not.
  Crouch,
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
