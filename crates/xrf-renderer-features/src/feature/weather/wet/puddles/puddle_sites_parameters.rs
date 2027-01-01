use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::feature::weather::wet::puddles::puddle_sites_uniform::PuddleSitesUniform;

/// Bindings of placing the puddle sites: the level surface's shape, its lowest heights, its water, and one site a cell
/// to write.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 0)]
pub(crate) struct PuddleSitesParameters {
  #[binding(2)]
  #[uniform]
  pub shape: UniformBinding<PuddleSitesUniform>,
  #[texture(d2, unfilterable)]
  pub heights: GraphTexture,
  #[texture(d2, depth)]
  pub water: GraphTexture,
  #[storage_texture(d2, rgba32float, write)]
  pub sites: GraphTexture,
}
