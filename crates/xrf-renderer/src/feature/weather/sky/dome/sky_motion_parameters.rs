use xrf_renderer_core::{GraphTexture, PassParameters};

/// Inputs of the sky's motion: the frame's depth, which marks the pixels where nothing was drawn.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct SkyMotionParameters {
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
}
