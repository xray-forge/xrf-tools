use crate::geometry::hierarchy::geometry_bounds::GeometryBounds;
use crate::geometry::hierarchy::geometry_node_kind::GeometryNodeKind;

/// Node of a level's visual tree (`g_tree`), in the order of the `level` file's visuals.
#[derive(Clone, Debug, PartialEq)]
pub struct GeometryNode {
  pub kind: GeometryNodeKind,
  pub sector: u16,
  pub bounds: GeometryBounds,
}
