use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;
use crate::feature::weather::fog::fog_scattering_uniform::FogScatteringUniform;

/// Inputs of one fog scattering stage: the image to blur or scatter, the previous blur, the depth, the lighting and the
/// settings of the stage.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct FogScatteringParameters<'a> {
  #[texture(d2, float)]
  pub source: GraphTexture,
  #[texture(d2, float)]
  pub blurred: GraphTexture,
  #[sampler(filtering)]
  pub source_sampler: &'a wgpu::Sampler,
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[uniform]
  pub lighting: UniformBinding<LightingUniform>,
  #[uniform]
  pub scattering: UniformBinding<FogScatteringUniform>,
}
