use xrf_renderer_core::{GraphTexture, PassParameters};

/// What reducing one of a pyramid's levels into up to six above it a tile at a time reads and writes: that level, and
/// each above it, bound where the depth's tiles bind their second to seventh; past the pyramid's top, a texel nothing
/// reads.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 0)]
pub(crate) struct PyramidLevelParameters {
  #[binding(1)]
  #[texture(d2, unfilterable)]
  pub source_level: GraphTexture,
  #[binding(6)]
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
