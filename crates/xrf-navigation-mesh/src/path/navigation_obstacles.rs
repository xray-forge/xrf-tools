use crate::mesh::navigation_polygon_id::NavigationPolygonId;
use crate::path::navigation_obstacle::NavigationObstacle;

/// Bodies that stand still on a mesh, by their polygon.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NavigationObstacles {
  obstacles: Vec<NavigationObstacle>,
}

impl NavigationObstacles {
  /// Creates the list of `obstacles`, given in any order.
  pub fn new(mut obstacles: Vec<NavigationObstacle>) -> Self {
    obstacles.sort_by_key(|obstacle| obstacle.location.polygon);

    Self { obstacles }
  }

  /// Returns those on polygon `id`.
  pub(crate) fn get_on(&self, id: NavigationPolygonId) -> &[NavigationObstacle] {
    let first: usize = self
      .obstacles
      .partition_point(|obstacle| obstacle.location.polygon < id);
    let rest: &[NavigationObstacle] = &self.obstacles[first..];

    &rest[..rest.partition_point(|obstacle| obstacle.location.polygon == id)]
  }
}
