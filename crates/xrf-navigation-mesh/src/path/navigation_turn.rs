use crate::mesh::navigation_location::NavigationLocation;

/// Turn of a path, walked to in a straight line from the one before (Detour's straight path vertex).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NavigationTurn {
  pub location: NavigationLocation,
  /// Whether a creature gets here off a ledge rather than on foot.
  pub is_drop: bool,
}
