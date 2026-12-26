use xrf_renderer_contract::StaticLayout;

/// Source of a geometry's vertex words and indices: host memory uploaded by the queue, or a staging buffer a loader
/// thread filled, copied on the GPU.
#[derive(Clone, Copy)]
pub(crate) enum StaticGeometrySource<'a> {
  Host {
    words: &'a [u32],
    indices: &'a [u32],
  },
  /// `vertex_count` vertices at byte `vertex_offset` of `buffer`, and `index_count` indices at byte `index_offset`.
  Staged {
    buffer: &'a wgpu::Buffer,
    vertex_offset: u64,
    index_offset: u64,
    vertex_count: u32,
    index_count: u32,
  },
}

impl StaticGeometrySource<'_> {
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
