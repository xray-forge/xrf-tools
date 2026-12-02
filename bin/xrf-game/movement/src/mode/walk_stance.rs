use xrf_game_objects::{StateDigest, StateHasher};

/// Actor stance, one per X-Ray actor box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WalkStance {
  /// Upright (`ph_box0`).
  #[default]
  Standing,
  /// Crouched with crouch held (`ph_box1`).
  Crouching,
  /// Low crouch with crouch and accel held (`ph_box2`).
  CrouchingLow,
}

impl StateDigest for WalkStance {
  fn digest(&self, hasher: &mut StateHasher) {
    hasher.write_tag(match self {
      Self::Standing => 0,
      Self::Crouching => 1,
      Self::CrouchingLow => 2,
    });
  }
}
