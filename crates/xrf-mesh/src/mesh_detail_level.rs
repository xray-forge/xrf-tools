/// Run of a mesh's indices that draws one detail level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MeshDetailLevel {
  /// First index of the run.
  pub start: u32,
  /// Number of indices, three a triangle.
  pub count: u32,
}
