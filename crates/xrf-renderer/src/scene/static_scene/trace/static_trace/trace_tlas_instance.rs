use crate::scene::static_scene::trace::static_trace::trace_structure::TraceStructure;

/// An instance of the top-level structure: the bottom-level structure it stands and its transform, as three rows.
#[derive(Clone, Copy, Debug)]
pub(super) struct TraceTlasInstance {
  pub(super) structure: TraceStructure,
  pub(super) transform: [f32; 12],
}
