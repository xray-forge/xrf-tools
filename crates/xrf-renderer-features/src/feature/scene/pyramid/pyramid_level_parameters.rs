use xrf_renderer_core::{GraphTexture, PassParameters};

/// Bindings that reduce one level of a pyramid into up to six above it, a tile at a time. The targets use the slots of
/// the depth tiles' second to seventh levels; past the pyramid's top they hold a texel never read.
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
