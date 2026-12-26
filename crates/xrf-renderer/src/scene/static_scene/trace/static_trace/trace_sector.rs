use crate::scene::static_scene::trace::static_trace::trace_blas::TraceBlas;

/// Bottom-level structures of a sector: one for its baked sections, if any, and one for each instanced mesh. Also holds
/// the first index they were built from, which changes when the sector moves in its arena.
pub(super) struct TraceSector {
  pub(super) baked: Option<TraceBlas>,
  pub(super) groups: Vec<TraceBlas>,
  pub(super) first_index: u32,
}
