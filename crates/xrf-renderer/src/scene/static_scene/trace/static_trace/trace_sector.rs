use crate::scene::static_scene::trace::static_trace::trace_blas::TraceBlas;

/// One sector's bottom-level structures, and the first index it was built over, which a sector moved in its arena
/// changes: its baked sections', where it has any, and each instanced mesh's.
pub(super) struct TraceSector {
  pub(super) baked: Option<TraceBlas>,
  pub(super) groups: Vec<TraceBlas>,
  pub(super) first_index: u32,
}
