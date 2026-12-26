use crate::object::compile::rigid::rigid_split::RigidSplit;

/// Children of a static object's OGF, in export order.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RigidGeometry {
  pub(crate) splits: Vec<RigidSplit>,
  /// Degenerate faces left out, whose corners stand within `EPS` of each other or pack onto one vertex.
  pub(crate) dropped_faces: usize,
}
