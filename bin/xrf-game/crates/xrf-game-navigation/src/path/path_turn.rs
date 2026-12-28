use xrf_game_serialization::StateSerialize;
use xrf_math::glam::Vec3;
use xrf_navigation_mesh::NavigationTurn;

/// Turn of a path, walked to in a straight line from the end of the one before (Detour's straight path vertex).
#[derive(Clone, Copy, Debug, PartialEq, StateSerialize)]
pub struct PathTurn {
  /// Engine-space position on the ground.
  pub position: Vec3,
  /// Ground under the turn, at a ledge the creature steps off there.
  pub landing: Option<Vec3>,
}

impl PathTurn {
  /// Returns the ground from which the path goes on.
  pub(crate) fn get_end(&self) -> Vec3 {
    self.landing.unwrap_or(self.position)
  }
}

impl From<NavigationTurn> for PathTurn {
  fn from(turn: NavigationTurn) -> Self {
    Self {
      position: turn.location.position,
      landing: turn.landing.map(|landing| landing.position),
    }
  }
}
