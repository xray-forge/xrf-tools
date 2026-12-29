use xrf_renderer_core::{GraphBuffer, GraphTexture, UniformBinding};

use crate::feature::lighting::shadows::cascades::sun_shadow_map_parameters::SunShadowMapParameters;
use crate::feature::lighting::shadows::shadow_uniform::ShadowUniform;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;

/// Frame-graph resources the lit passes of a view share: lighting and sun shadow uniforms, exposure, material and BRDF
/// tables, sun shadow maps, and their samplers.
#[derive(Clone, Copy)]
pub(crate) struct LightingHandles<'a> {
  pub lighting: UniformBinding<LightingUniform>,
  pub exposure: GraphBuffer,
  pub material_lut: GraphTexture,
  pub brdf_table: GraphTexture,
  pub lut_sampler: &'a wgpu::Sampler,
  pub sun_maps: SunShadowMapParameters,
  pub shadows: UniformBinding<ShadowUniform>,
  pub shadow_compare: &'a wgpu::Sampler,
}
