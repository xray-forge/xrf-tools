use xrf_renderer_core::GraphTexture;

/// The level's surface as the wetting reads it, in a frame's graph: its lowest heights, its puddles and its water's
/// depth, dry stand-ins where none is drawn.
#[derive(Clone, Copy)]
pub(crate) struct LevelSurfaceTextures {
  pub lowest: GraphTexture,
  pub puddles: GraphTexture,
  pub water: GraphTexture,
}
