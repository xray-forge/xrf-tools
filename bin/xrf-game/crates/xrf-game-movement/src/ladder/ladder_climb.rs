use xrf_game_objects::{StateDigest, StateHasher};
use xrf_math::glam::Vec3;

/// Stage of climbing a ladder the actor holds (`CElevatorState::Estate`); letting go of it (`clbNoLadder`) drops the
/// ladder itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LadderClimb {
  /// Touching it, not climbing (`clbNone`).
  Touching,
  /// By its upper end, walking (`clbNearUp`).
  NearUpper,
  /// By its lower end, walking (`clbNearDown`).
  NearLower,
  /// On it, going up or holding still, without gravity (`clbClimbingUp`).
  ClimbingUp,
  /// On it, going down, without gravity (`clbClimbingDown`).
  ClimbingDown,
  /// Stepping off it sideways (`clbDepart`): the ladder is held, unclimbed, until the actor is `from` far enough or
  /// `seconds` long enough off it.
  Departing { from: Vec3, seconds: f32 },
}

impl LadderClimb {
  /// Returns whether the actor is on the ladder, gravity off (`ClimbingState`).
  pub fn is_climbing(self) -> bool {
    matches!(self, Self::ClimbingUp | Self::ClimbingDown)
  }
}

impl StateDigest for LadderClimb {
  fn digest(&self, hasher: &mut StateHasher) {
    match self {
      Self::Touching => hasher.write_tag(0),
      Self::NearUpper => hasher.write_tag(1),
      Self::NearLower => hasher.write_tag(2),
      Self::ClimbingUp => hasher.write_tag(3),
      Self::ClimbingDown => hasher.write_tag(4),
      Self::Departing { from, seconds } => {
        hasher.write_tag(5);
        from.digest(hasher);
        seconds.digest(hasher);
      }
    }
  }
}
