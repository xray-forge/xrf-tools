use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::feature::image::antialiasing::antialiasing_uniform::AntialiasingUniform;

/// Parameters of an SMAA stage: the drawn scene, the edges and blend weights (empty textures until written), the area
/// and search lookups, and two samplers.
#[derive(PassParameters)]
#[parameters(group = 0)]
pub(crate) struct SmaaParameters<'a> {
  #[texture(d2, float)]
  pub source: GraphTexture,
  #[texture(d2, float)]
  pub edges_texture: GraphTexture,
  #[texture(d2, float)]
  pub weights_texture: GraphTexture,
  #[texture(d2, float)]
  pub area_texture: GraphTexture,
  #[texture(d2, float)]
  pub search_texture: GraphTexture,
  #[uniform]
  pub antialiasing: UniformBinding<AntialiasingUniform>,
  #[sampler(filtering)]
  pub linear_sampler: &'a wgpu::Sampler,
  #[sampler(filtering)]
  pub point_sampler: &'a wgpu::Sampler,
}
