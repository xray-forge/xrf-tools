use xrf_game_archive::Archived;
use xrf_math::glam::Vec3;

/// Stage of climbing a ladder the actor holds (`CElevatorState::Estate`); letting go of it (`clbNoLadder`) drops the
/// ladder itself.
#[derive(Clone, Copy, Debug, PartialEq, Archived)]
pub enum LadderClimb {
  /// Touching it, not climbing (`clbNone`).
  #[archived(tag = 0)]
  Touching,
  /// By its upper end, walking (`clbNearUp`).
  #[archived(tag = 1)]
  NearUpper,
  /// By its lower end, walking (`clbNearDown`).
  #[archived(tag = 2)]
  NearLower,
  /// On it, going up or holding still, without gravity (`clbClimbingUp`).
  #[archived(tag = 3)]
  ClimbingUp,
  /// On it, going down, without gravity (`clbClimbingDown`).
  #[archived(tag = 4)]
  ClimbingDown,
  /// Stepping off it sideways (`clbDepart`): the ladder is held, unclimbed, until the actor is `from` far enough or
  /// `seconds` long enough off it.
  #[archived(tag = 5)]
  Departing { from: Vec3, seconds: f32 },
}

impl LadderClimb {
  /// Returns whether the actor is on the ladder, gravity off (`ClimbingState`).
  pub fn is_climbing(self) -> bool {
    matches!(self, Self::ClimbingUp | Self::ClimbingDown)
  }
}
