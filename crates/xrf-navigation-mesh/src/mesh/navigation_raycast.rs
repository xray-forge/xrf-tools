use crate::mesh::navigation_location::NavigationLocation;

/// End of a straight walk over a mesh (Unity `NavMeshHit`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NavigationRaycast {
  /// Requested end, or the last point on the way to it that can be stood on.
  pub location: NavigationLocation,
  /// Whether the walk ended short, at a wall.
  pub is_blocked: bool,
}
