use xray_chunk::ChunkDataSource;
use xray_level::LevelGeomSource;
use xray_ogf::OgfGeometryContainerChunk;
use xrf_error::XrfResult;

use crate::pack::buffer::visual_index_window::VisualIndexWindow;
use crate::pack::visual_conversion::reverse_triangle_winding;

/// Run of `level.geom` indices that one drawable names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct SectorIndexRange {
  pub(crate) buffer: u32,
  pub(crate) base: u32,
  pub(crate) count: u32,
}

impl SectorIndexRange {
  /// Creates the range that a geometry container declares.
  pub(crate) const fn of(container: &OgfGeometryContainerChunk) -> Self {
    Self {
      base: container.index_base,
      buffer: container.index_buffer_id,
      count: container.index_count,
    }
  }

  /// Reads one window of the range in renderer winding, with `onto` added to every index.
  ///
  /// # Errors
  ///
  /// Returns an error when the window leaves the range or the buffer, or an index is not below `vertex_count`.
  pub(crate) fn read_window<D: ChunkDataSource>(
    &self,
    source: &LevelGeomSource<D>,
    window: VisualIndexWindow,
    vertex_count: u32,
    onto: u32,
  ) -> XrfResult<Vec<u32>> {
    window.check(self.count)?;

    let indices: Vec<u16> = source.read_indices(self.buffer, window.start_at(self.base)?, window.count)?;

    VisualIndexWindow::check_vertices(&indices, vertex_count)?;

    let mut rebased: Vec<u32> = indices.iter().map(|index| onto + u32::from(*index)).collect();

    reverse_triangle_winding(&mut rebased);

    Ok(rebased)
  }
}
