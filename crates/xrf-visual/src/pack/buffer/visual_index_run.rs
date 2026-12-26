use crate::pack::buffer::visual_index_fault::VisualIndexFault;
use crate::pack::buffer::visual_index_window::VisualIndexWindow;

/// All indices of a mesh, checked once against its vertex count.
///
/// A progressive mesh has dozens of windows, each nearly the whole run. When the run is sound, a window needs only a
/// bounds check; reading the indices of every window dominated packing.
pub(crate) struct VisualIndexRun<'a> {
  indices: &'a [u16],
  vertex_count: u32,
  /// Whether every index names an existing vertex; otherwise the indices of each window are checked separately.
  is_sound: bool,
}

impl<'a> VisualIndexRun<'a> {
  /// Creates a run and checks `indices` against `vertex_count`.
  pub(crate) fn new(indices: &'a [u16], vertex_count: u32) -> Self {
    Self {
      indices,
      vertex_count,
      is_sound: VisualIndexWindow::check_vertices(indices, vertex_count).is_ok(),
    }
  }

  /// Checks that a window starts on a triangle, lies within the run and names only existing vertices.
  pub(crate) fn check(&self, window: VisualIndexWindow) -> Result<(), VisualIndexFault> {
    match self.is_sound {
      true => window.check(u32::try_from(self.indices.len()).unwrap_or(u32::MAX)),
      false => window.select(self.indices, self.vertex_count).map(|_| ()),
    }
  }
}
