use crate::navigation::navigation_location::NavigationLocation;

/// End of a straight walk over a level's navigation grid (Unity `NavMeshHit`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NavigationRaycast {
  /// Requested end, or the last point on the way to it that can be stood on.
  pub location: NavigationLocation,
  /// Whether the walk ended short, at a cell edge no link crosses.
  pub is_blocked: bool,
}
