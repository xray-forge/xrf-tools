/// Where one geometry of a staged sector sits in its staging buffer: the byte offsets of its vertex words and indices.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct StaticStagedRange {
  pub vertex_offset: u64,
  pub index_offset: u64,
}
