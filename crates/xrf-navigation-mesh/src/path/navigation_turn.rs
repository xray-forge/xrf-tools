use crate::mesh::navigation_location::NavigationLocation;

/// Turn of a path, walked to in a straight line from the end of the one before (Detour's straight path vertex).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NavigationTurn {
  pub location: NavigationLocation,
  /// Ground under the turn, at a ledge a creature steps off there.
  pub landing: Option<NavigationLocation>,
}

impl NavigationTurn {
  /// Returns the ground from which the path goes on.
  pub fn get_end(self) -> NavigationLocation {
    self.landing.unwrap_or(self.location)
  }
}
