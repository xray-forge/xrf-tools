/// One triangle of the shape being collapsed.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ProgressiveTriangle {
  pub(crate) corners: [u16; 3],
  /// Sliding window level; a collapse makes its triangles on the level after its own.
  pub(crate) level: u32,
  pub(crate) is_alive: bool,
}
