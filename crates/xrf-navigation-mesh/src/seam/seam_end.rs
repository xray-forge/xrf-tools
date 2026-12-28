/// End of a [`crate::seam::seam_edge::SeamEdge`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct SeamEnd {
  /// Column or row along the seam.
  pub(crate) along: u32,
  /// Vertex of the mesh.
  pub(crate) vertex: u32,
}
