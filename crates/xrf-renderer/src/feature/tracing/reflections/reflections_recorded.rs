use xrf_renderer_core::GraphTexture;

/// Outputs of the traced reflections: the light combine reads (the written history, or the trace itself when DLSS ray
/// reconstruction takes it raw), the reason each ray ended for the ends view, and the trace with the ray's length in
/// alpha for the guides.
#[derive(Clone, Copy)]
pub(crate) struct ReflectionsRecorded {
  pub radiance: GraphTexture,
  pub ends: GraphTexture,
  pub trace: GraphTexture,
}
