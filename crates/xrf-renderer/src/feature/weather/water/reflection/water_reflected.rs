use xrf_renderer_core::GraphTexture;

/// Reflection of the refractive water after a frame: blurred, for rough water, and the history written, for smooth
/// water.
pub(crate) struct WaterReflected {
  pub blurred: GraphTexture,
  pub history: GraphTexture,
}
