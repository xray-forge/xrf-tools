use crate::mesh::navigation_location::NavigationLocation;

/// End of a leg.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum LegGoal {
  /// Given place.
  Place(NavigationLocation),
  /// First polygon reached of a cluster.
  Cluster(u32),
}
