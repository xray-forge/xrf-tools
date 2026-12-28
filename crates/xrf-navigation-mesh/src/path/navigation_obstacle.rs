use xrf_math::glam::Vec2;

use crate::mesh::navigation_location::NavigationLocation;

/// Body that stands still on a mesh (Unity `NavMeshObstacle`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NavigationObstacle {
  pub location: NavigationLocation,
  /// Radius in metres.
  pub radius: f32,
}

impl NavigationObstacle {
  /// Returns the x and z it stands at.
  pub(crate) fn get_place(self) -> Vec2 {
    Vec2::new(self.location.position.x, self.location.position.z)
  }
}
