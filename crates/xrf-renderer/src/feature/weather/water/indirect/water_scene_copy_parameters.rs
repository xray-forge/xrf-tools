use xrf_renderer_core::{GraphTexture, PassParameters};

/// What the refractive water's own copy of the frame before it reads: the frame as it stands then.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 0)]
pub(crate) struct WaterSceneCopyParameters {
  #[texture(d2, float)]
  pub scene: GraphTexture,
}
