use xrf_game_archive::Archived;

/// Actor stance, one per X-Ray actor box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Archived)]
pub enum WalkStance {
  /// Upright (`ph_box0`).
  #[archived(tag = 0)]
  #[default]
  Standing,
  /// Crouched with crouch held (`ph_box1`).
  #[archived(tag = 1)]
  Crouching,
  /// Low crouch with crouch and accel held (`ph_box2`).
  #[archived(tag = 2)]
  CrouchingLow,
}
