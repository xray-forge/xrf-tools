use xrf_game_serialization::StateSerialize;
use xrf_math::glam::Vec3;
use xrf_navigation_mesh::NavigationMesh;

/// Place a goal source sends a creature to, and how it goes there (Unreal `FAIMoveRequest`).
#[derive(Clone, Copy, Debug, PartialEq, StateSerialize)]
pub struct MoveGoal {
  /// Engine-space position to reach, or the ground nearest to it.
  pub position: Vec3,
  /// Speed in m/s.
  pub speed: f32,
  /// Metres from the position within which it is reached.
  pub acceptance_radius: f32,
  /// Whether the creature slows down to stand there rather than walk through (Unity `autoBraking`).
  pub is_stop: bool,
}

impl MoveGoal {
  /// Metres within which a patrol point is reached (`CPatrolPathManager`).
  pub const ACCEPTANCE_RADIUS: f32 = 0.1;

  /// Metres aside within which a goal finds its ground.
  const GROUND_REACH: f32 = 11.0;

  /// Returns the place on the ground of `mesh` at which the goal is reached, or `None` without any near.
  pub(crate) fn locate(&self, mesh: &NavigationMesh) -> Option<Vec3> {
    mesh
      .find_ground(self.position, Self::GROUND_REACH)
      .map(|ground| ground.position)
  }
}
