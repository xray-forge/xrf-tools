use xrf_game_archive::Archived;
use xrf_math::glam::Vec3;

/// Stage of climbing a held ladder (`CElevatorState::Estate`). Letting go (`clbNoLadder`) drops the ladder itself.
#[derive(Clone, Copy, Debug, PartialEq, Archived)]
pub enum LadderClimb {
  /// Touching the ladder without climbing (`clbNone`).
  #[archived(tag = 0)]
  Touching,
  /// Walking by the upper end (`clbNearUp`).
  #[archived(tag = 1)]
  NearUpper,
  /// Walking by the lower end (`clbNearDown`).
  #[archived(tag = 2)]
  NearLower,
  /// Going up or holding still on the ladder, without gravity (`clbClimbingUp`).
  #[archived(tag = 3)]
  ClimbingUp,
  /// Going down the ladder, without gravity (`clbClimbingDown`).
  #[archived(tag = 4)]
  ClimbingDown,
  /// Stepping off sideways (`clbDepart`). The ladder is held, unclimbed, until the actor is near an end, far enough
  /// from `from`, or `seconds` is long enough.
  #[archived(tag = 5)]
  Departing { from: Vec3, seconds: f32 },
}

impl LadderClimb {
  /// Returns whether the actor is on the ladder, gravity off (`ClimbingState`).
  pub fn is_climbing(self) -> bool {
    matches!(self, Self::ClimbingUp | Self::ClimbingDown)
  }
}
