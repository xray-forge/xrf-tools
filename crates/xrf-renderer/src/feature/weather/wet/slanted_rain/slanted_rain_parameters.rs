use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::feature::weather::wet::wet_uniform::WetUniform;

/// Bindings of finding the slanted rain's shares over the ground: the rain shadow map with its pyramid, the level
/// surface's lowest heights, the windows of both maps, and the map to write.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 0)]
pub(crate) struct SlantedRainParameters {
  #[texture(d2, depth)]
  pub cover: GraphTexture,
  #[texture(d2, unfilterable)]
  pub cover_pyramid: GraphTexture,
  #[texture(d2, unfilterable)]
  pub surface_lowest: GraphTexture,
  #[uniform]
  pub wet: UniformBinding<WetUniform>,
  #[storage_texture(d2, rgba16float, write)]
  pub slanted_rain: GraphTexture,
}
