/// One sector's bottom-level structures, and the first index it was built over, which a sector moved in its arena
/// changes: its baked sections', where it has any, and each instanced mesh's.
pub(super) struct TraceSector {
  pub(super) baked: Option<wgpu::Blas>,
  pub(super) groups: Vec<wgpu::Blas>,
  pub(super) first_index: u32,
}
