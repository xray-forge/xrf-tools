use xrf_renderer_core::{GraphTexture, PassParameters};

/// Input of the refractive water's own scene copy: the frame before the water.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 0)]
pub(crate) struct WaterSceneCopyParameters {
  #[texture(d2, float)]
  pub scene: GraphTexture,
}
