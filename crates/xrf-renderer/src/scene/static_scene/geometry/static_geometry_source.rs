use xrf_renderer_contract::StaticLayout;

/// Where one geometry's vertex words and indices are read from as an item is written: memory, which the queue uploads,
/// or a staging buffer a loader thread filled, which the GPU copies with nothing copied on the render thread.
#[derive(Clone, Copy)]
pub(crate) enum StaticGeometrySource<'a> {
  Words {
    words: &'a [u32],
    indices: &'a [u32],
  },
  /// `vertex_count` vertices at byte `words` of `buffer`, then `index_count` indices at byte `indices`.
  Staged {
    buffer: &'a wgpu::Buffer,
    words: u64,
    indices: u64,
    vertex_count: u32,
    index_count: u32,
  },
}

impl StaticGeometrySource<'_> {
  pub(crate) fn count_vertices(&self) -> u32 {
    match self {
      Self::Words { words, .. } => (words.len() / StaticLayout::STRIDE as usize) as u32,
      Self::Staged { vertex_count, .. } => *vertex_count,
    }
  }

  pub(crate) fn count_indices(&self) -> u32 {
    match self {
      Self::Words { indices, .. } => indices.len() as u32,
      Self::Staged { index_count, .. } => *index_count,
    }
  }
}
