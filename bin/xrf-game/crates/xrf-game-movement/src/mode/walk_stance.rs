use xrf_game_serialization::StateSerialize;

/// Stance of the actor, one per X-Ray actor box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, StateSerialize)]
pub enum WalkStance {
  /// Upright (`ph_box0_size`).
  #[state(tag = 0)]
  #[default]
  Standing,
  /// Crouched, with crouch held (`ph_box1_size`).
  #[state(tag = 1)]
  Crouching,
  /// Low crouch, with crouch and accelerate held (`ph_box2_size`).
  #[state(tag = 2)]
  CrouchingLow,
}
