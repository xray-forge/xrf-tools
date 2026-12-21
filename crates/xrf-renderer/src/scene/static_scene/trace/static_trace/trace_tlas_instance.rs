use crate::scene::static_scene::trace::static_trace::trace_structure::TraceStructure;

/// An instance of the top-level structure: the bottom-level structure it stands, its transform, as three rows, and the
/// mask a ray meets it by.
#[derive(Clone, Copy, Debug)]
pub(super) struct TraceTlasInstance {
  pub(super) structure: TraceStructure,
  pub(super) transform: [f32; 12],
  pub(super) mask: u8,
}
