use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::feature::tracing::rtgi::rtgi_uniform::RtgiUniform;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;

/// Bindings of the traced indirect light: the G-buffer's normals, depth and marks, the lighting and the material table
/// that light a hit, and its own uniform.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct RtgiParameters<'a> {
  #[texture(d2, unfilterable)]
  pub normal_target: GraphTexture,
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub material_target: GraphTexture,
  #[uniform]
  pub lighting: UniformBinding<LightingUniform>,
  #[texture(d3, float)]
  pub material_lut: GraphTexture,
  #[sampler(filtering)]
  pub lut_sampler: &'a wgpu::Sampler,
  #[uniform]
  pub indirect: UniformBinding<RtgiUniform>,
}
