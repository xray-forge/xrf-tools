use xrf_game_archive::Archived;

/// Stance of the actor, one per X-Ray actor box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Archived)]
pub enum WalkStance {
  /// Upright (`ph_box0_size`).
  #[archived(tag = 0)]
  #[default]
  Standing,
  /// Crouched, with crouch held (`ph_box1_size`).
  #[archived(tag = 1)]
  Crouching,
  /// Low crouch, with crouch and accelerate held (`ph_box2_size`).
  #[archived(tag = 2)]
  CrouchingLow,
}
