use xrf_renderer_core::{GraphTexture, IncludedParameters};

/// The sun's shadow maps as a pass reading them binds them: the near cascades' array, the far cascades' and the frame
/// layers beside them, each at its own size and a lit stand-in where not made.
#[derive(Clone, Copy, IncludedParameters)]
pub(crate) struct SunShadowMapParameters {
  #[texture(d2_array, depth)]
  pub near: GraphTexture,
  #[texture(d2_array, depth)]
  pub far: GraphTexture,
  #[texture(d2_array, depth)]
  pub frame: GraphTexture,
}
