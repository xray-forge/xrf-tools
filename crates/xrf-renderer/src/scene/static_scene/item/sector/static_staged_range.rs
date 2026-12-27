/// Range of a geometry in its sector's staging buffer: byte offsets and counts of its vertices and indices.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct StaticStagedRange {
  pub vertex_offset: u64,
  pub index_offset: u64,
  pub vertex_count: u32,
  pub index_count: u32,
}
