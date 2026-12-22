use crate::navigation::navigation_location::NavigationLocation;

/// How far a straight walk over a level's navigation grid gets (Unity `NavMeshHit`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NavigationRaycast {
  /// The end asked for, or the last point on the way to it that can be stood on.
  pub location: NavigationLocation,
  /// Whether the walk ended short, at a cell edge no link crosses.
  pub is_blocked: bool,
}
