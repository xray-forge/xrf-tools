use xrf_game_archive::Archived;
use xrf_math::glam::Vec3;

/// A place a goal source sends a creature to, and how it goes there (Unreal `FAIMoveRequest`).
#[derive(Clone, Copy, Debug, PartialEq, Archived)]
pub struct MoveGoal {
  /// Engine-space position to reach.
  pub position: Vec3,
  /// Speed to move at in metres a second.
  pub speed: f32,
  /// Distance from the position within which it is reached, in metres.
  pub acceptance_radius: f32,
}

impl MoveGoal {
  /// Distance within which a patrol point is reached (`CPatrolPathManager`).
  pub const ACCEPTANCE_RADIUS: f32 = 0.1;

  /// Whether a creature standing at `position` has reached the goal, measured in the level's plane: the creature stands
  /// on the ground, which a goal placed above or below it need not touch.
  pub fn is_reached_at(&self, position: Vec3) -> bool {
    let offset: Vec3 = position - self.position;

    offset.x * offset.x + offset.z * offset.z <= self.acceptance_radius * self.acceptance_radius
  }
}
