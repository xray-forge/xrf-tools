use xrf_math::glam::Vec3;

use crate::mesh::navigation_link_kind::NavigationLinkKind;
use crate::mesh::navigation_location::NavigationLocation;

/// End of a straight walk over a mesh (Unity `NavMeshHit`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NavigationRaycast {
  /// Requested end, or the last point on the way to it that can be stood on.
  pub location: NavigationLocation,
  /// Whether the walk ended short, at a wall.
  pub is_blocked: bool,
}

impl NavigationRaycast {
  /// Returns whether the walk got to `to` and not to a floor over or under it.
  pub(crate) fn is_at(self, to: Vec3) -> bool {
    !self.is_blocked && (self.location.position.y - to.y).abs() <= NavigationLinkKind::MAX_STEP
  }
}
