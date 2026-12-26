use xrf_renderer_core::GraphTexture;

/// Targets that the wetting writes for the reflections and the combine: the wet surface of the puddled patch, and the
/// gloss of the reflections' wet reach. Each is an empty texture while dry.
#[derive(Clone, Copy)]
pub(crate) struct WetTargets {
  pub surface: GraphTexture,
  pub reach: GraphTexture,
}
