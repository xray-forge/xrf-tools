use xrf_math::glam::Vec3;

use crate::mesh::navigation_link_kind::NavigationLinkKind;
use crate::mesh::navigation_polygon_id::NavigationPolygonId;

/// Way from one polygon to another that no plain step crosses. It leads one way: a way back is a link of its own.
///
/// Unity and Godot call it a navigation link, Recast an off-mesh connection.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NavigationLink {
  pub kind: NavigationLinkKind,
  /// Polygon the link leads to.
  pub polygon: NavigationPolygonId,
  /// Ground the link starts from, on the polygon it belongs to.
  pub start: Vec3,
  /// Ground the link ends at.
  pub end: Vec3,
}
