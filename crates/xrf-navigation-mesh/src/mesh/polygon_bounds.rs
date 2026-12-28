use xrf_math::glam::{Vec2, Vec3};

use crate::mesh::navigation_mesh::NavigationMesh;
use crate::mesh::navigation_polygon::NavigationPolygon;

/// Box round a polygon seen from above, so that a lookup passes by most of a tile's polygons without reading them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PolygonBounds {
  minimum: Vec2,
  maximum: Vec2,
}

impl PolygonBounds {
  /// Finds the boxes of the polygons of `mesh`.
  pub(crate) fn find_all(mesh: &NavigationMesh) -> Vec<Self> {
    mesh
      .get_polygon_ids()
      .map(|id| Self::of(mesh.get_polygon(id)))
      .collect()
  }

  /// Returns whether the box touches the one from `minimum` to `maximum`.
  pub(crate) fn is_touching(self, minimum: Vec2, maximum: Vec2) -> bool {
    self.minimum.cmple(maximum).all() && self.maximum.cmpge(minimum).all()
  }

  fn of(polygon: NavigationPolygon<'_>) -> Self {
    let corners = polygon.get_corners().map(|corner: Vec3| Vec2::new(corner.x, corner.z));

    Self {
      minimum: corners.clone().fold(Vec2::INFINITY, Vec2::min),
      maximum: corners.fold(Vec2::NEG_INFINITY, Vec2::max),
    }
  }
}
