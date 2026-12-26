/// One edge collapse, which moves a vertex onto a neighbour: the triangles it removed and those it made.
#[derive(Clone, Debug)]
pub(crate) struct ProgressiveCollapse {
  /// The vertex the collapse removes.
  pub(crate) binned: u16,
  /// The sliding window level it was made on.
  pub(crate) level: u32,
  /// Removed triangles, by index into the shape: those remapped onto the kept vertex, then those the collapsed edge
  /// closed.
  pub(crate) removed: Vec<u32>,
  /// New triangles, one for each remapped triangle, in their order.
  pub(crate) added: Vec<u32>,
}
