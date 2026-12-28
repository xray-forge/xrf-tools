use xrf_renderer_core::GraphTexture;

/// Level surface in the frame's graph, as the wetting reads it: the lowest heights, the puddles, the slanted rain on
/// its ground and the water's depth, with dry stand-ins when none is drawn.
#[derive(Clone, Copy)]
pub(crate) struct LevelSurfaceTextures {
  pub lowest: GraphTexture,
  pub puddles: GraphTexture,
  pub slanted_rain: GraphTexture,
  pub water: GraphTexture,
}
