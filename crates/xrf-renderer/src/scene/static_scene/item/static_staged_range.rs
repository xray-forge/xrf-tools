/// Where one geometry of a staged sector sits in its staging buffer, the byte offsets of its vertex words and indices,
/// and how many of each it holds, as its words are let go once staged.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct StaticStagedRange {
  pub vertex_offset: u64,
  pub index_offset: u64,
  pub vertex_count: u32,
  pub index_count: u32,
}
