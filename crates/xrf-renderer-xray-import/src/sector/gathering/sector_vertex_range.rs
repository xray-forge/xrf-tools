use xray_chunk::ChunkDataSource;
use xray_level::{LevelGeomSource, LevelVertexPayload};
use xray_ogf::OgfGeometryContainerChunk;
use xrf_error::XrfResult;

/// Run of `level.geom` vertices that one visual names; visuals with the same range share its vertices.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct SectorVertexRange {
  pub(crate) buffer: u32,
  pub(crate) base: u32,
  pub(crate) count: u32,
}

impl SectorVertexRange {
  /// Creates the range that a geometry container declares.
  pub(crate) const fn of(container: &OgfGeometryContainerChunk) -> Self {
    Self {
      base: container.vertex_base,
      buffer: container.vertex_buffer_id,
      count: container.vertex_count,
    }
  }

  /// Reads its vertices as stored.
  ///
  /// # Errors
  ///
  /// Returns an error when it leaves the buffer, or the buffer's declaration is none that xrLC writes.
  pub(crate) fn read<D: ChunkDataSource>(&self, source: &LevelGeomSource<D>) -> XrfResult<LevelVertexPayload> {
    source.read_vertex_payload(self.buffer, self.base, self.count)
  }
}
