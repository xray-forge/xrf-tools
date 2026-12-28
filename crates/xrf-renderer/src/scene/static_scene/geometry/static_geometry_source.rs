use xrf_renderer_contract::StaticLayout;
use xrf_renderer_core::StagedLane;

/// Source of a geometry's vertex words and indices: host memory uploaded by the queue, or staging buffers a loader
/// thread filled, copied on the GPU.
pub(crate) enum StaticGeometrySource<'a> {
  Host { words: &'a [u32], indices: &'a [u32] },
  Staged { vertices: StagedLane, indices: StagedLane },
}

impl StaticGeometrySource<'_> {
  pub(crate) const EMPTY: Self = Self::Host {
    words: &[],
    indices: &[],
  };

  pub(crate) fn count_vertices(&self) -> u32 {
    match self {
      Self::Host { words, .. } => (words.len() / StaticLayout::STRIDE as usize) as u32,
      Self::Staged { vertices, .. } => vertices.count,
    }
  }

  pub(crate) fn count_indices(&self) -> u32 {
    match self {
      Self::Host { indices, .. } => indices.len() as u32,
      Self::Staged { indices, .. } => indices.count,
    }
  }
}
