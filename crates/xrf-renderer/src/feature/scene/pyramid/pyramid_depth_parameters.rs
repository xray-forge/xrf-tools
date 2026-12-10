use xrf_renderer_core::{GraphTexture, PassParameters};

/// What reducing the depth into a pyramid's first `DepthPyramidPass::TILE_LEVELS` levels a tile at a time reads and
/// writes: the depth, and each of those levels.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 0)]
pub(crate) struct PyramidDepthParameters {
  #[texture(d2, depth)]
  pub source_depth: GraphTexture,
  #[binding(5)]
  #[storage_texture(d2, r32float, write)]
  pub tile_level_0: GraphTexture,
  #[storage_texture(d2, r32float, write)]
  pub tile_level_1: GraphTexture,
  #[storage_texture(d2, r32float, write)]
  pub tile_level_2: GraphTexture,
  #[storage_texture(d2, r32float, write)]
  pub tile_level_3: GraphTexture,
  #[storage_texture(d2, r32float, write)]
  pub tile_level_4: GraphTexture,
  #[storage_texture(d2, r32float, write)]
  pub tile_level_5: GraphTexture,
  #[storage_texture(d2, r32float, write)]
  pub tile_level_6: GraphTexture,
}
