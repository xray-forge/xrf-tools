use xrf_renderer_contract::StaticLayout;
use xrf_renderer_core::StagingBuffer;

use crate::scene::static_scene::item::sector::static_staged_range::StaticStagedRange;

/// Source of a geometry's vertex words and indices: host memory uploaded by the queue, or a staging buffer a loader
/// thread filled, copied on the GPU.
pub(crate) enum StaticGeometrySource<'a> {
  Host {
    words: &'a [u32],
    indices: &'a [u32],
  },
  /// `vertex_count` vertices at byte `vertex_offset` of `buffer`, and `index_count` indices at byte `index_offset`.
  Staged {
    buffer: wgpu::Buffer,
    vertex_offset: u64,
    index_offset: u64,
    vertex_count: u32,
    index_count: u32,
  },
}

impl StaticGeometrySource<'_> {
  pub(crate) const EMPTY: Self = Self::Host {
    words: &[],
    indices: &[],
  };

  /// Returns a geometry's `range` in the buffer it was staged in; empty without one.
  pub(crate) fn from_staging(staging: Option<&StagingBuffer>, range: StaticStagedRange) -> Self {
    staging.map_or(Self::EMPTY, |staging| Self::Staged {
      buffer: staging.get_buffer().clone(),
      vertex_offset: range.vertex_offset,
      index_offset: range.index_offset,
      vertex_count: range.vertex_count,
      index_count: range.index_count,
    })
  }

  pub(crate) fn count_vertices(&self) -> u32 {
    match self {
      Self::Host { words, .. } => (words.len() / StaticLayout::STRIDE as usize) as u32,
      Self::Staged { vertex_count, .. } => *vertex_count,
    }
  }

  pub(crate) fn count_indices(&self) -> u32 {
    match self {
      Self::Host { indices, .. } => indices.len() as u32,
      Self::Staged { index_count, .. } => *index_count,
    }
  }
}
