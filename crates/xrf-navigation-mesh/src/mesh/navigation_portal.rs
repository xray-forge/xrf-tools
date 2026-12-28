use crate::mesh::navigation_polygon_id::NavigationPolygonId;

/// Part of a polygon's edge open to a neighbour.
///
/// Its ends are vertices of the mesh ([`crate::NavigationMesh::get_vertex`]), left and right as seen when leaving.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NavigationPortal {
  pub polygon: NavigationPolygonId,
  pub left: u32,
  pub right: u32,
}
