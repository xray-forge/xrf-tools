use crate::scene::static_scene::trace::static_trace::trace_structures::TraceStructures;

/// Structures of a sector in the scene, with the first index they were built from, which changes when the sector moves
/// in its arena.
pub(super) struct TraceSector {
  pub(super) structures: TraceStructures,
  pub(super) first_index: u32,
}
