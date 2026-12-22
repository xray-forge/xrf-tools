use xrf_game_archive::Archived;
use xrf_math::glam::Vec3;

/// Where a goal source wants an object to go, written for navigation to turn into a move target (Unreal
/// `FAIMoveRequest`).
#[derive(Clone, Copy, Debug, PartialEq, Archived)]
pub struct MoveRequest {
  /// Engine-space position to reach.
  pub goal: Vec3,
  /// Level graph node at the goal.
  pub level_vertex: u32,
  /// Speed to move at in metres a second.
  pub speed: f32,
  /// Distance from the goal within which it is reached, in metres.
  pub acceptance_radius: f32,
}

impl MoveRequest {
  /// Distance within which a patrol point is reached (`CPatrolPathManager`).
  pub const ACCEPTANCE_RADIUS: f32 = 0.1;

  /// Whether an object standing at `position` has reached the goal, measured in the level's plane: the object stands on
  /// the ground, which a goal placed above or below it need not touch.
  pub fn is_reached_at(&self, position: Vec3) -> bool {
    let offset: Vec3 = position - self.goal;

    offset.x * offset.x + offset.z * offset.z <= self.acceptance_radius * self.acceptance_radius
  }
}
