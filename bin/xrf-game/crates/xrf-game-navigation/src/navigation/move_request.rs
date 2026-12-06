use xrf_game_objects::{StateDigest, StateHasher};
use xrf_math::glam::Vec3;

/// Where a goal source wants an object to go, written for navigation to turn into a move target (Unreal
/// `FAIMoveRequest`).
#[derive(Clone, Copy, Debug, PartialEq)]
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
}

impl StateDigest for MoveRequest {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      goal,
      level_vertex,
      speed,
      acceptance_radius,
    } = self;

    goal.digest(hasher);
    level_vertex.digest(hasher);
    speed.digest(hasher);
    acceptance_radius.digest(hasher);
  }
}
