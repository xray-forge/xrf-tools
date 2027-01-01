use crate::scene::static_scene::trace::static_trace::trace_structure::TraceStructure;

/// Instance of the top level: its bottom-level structure, its transform as three rows, and its ray mask.
#[derive(Clone, Copy, Debug)]
pub(super) struct TraceTlasInstance {
  pub(super) structure: TraceStructure,
  pub(super) transform: [f32; 12],
  pub(super) mask: u8,
}
