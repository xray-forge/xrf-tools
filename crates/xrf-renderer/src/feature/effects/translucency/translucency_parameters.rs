use xrf_renderer_core::{GraphTexture, PassParameters, StorageValue, UniformBinding};

use crate::feature::image::exposure::adaptation::exposure_state::ExposureState;
use crate::feature::lighting::shadows::cascades::sun_shadow_map_parameters::SunShadowMapParameters;
use crate::feature::lighting::shadows::shadow_uniform::ShadowUniform;
use crate::pass::frame_lighting::lighting_uniform::LightingUniform;

/// Bindings of the translucent surfaces beside their textures: the frame's lighting and exposure, the material table,
/// the sun's shadow cascades, and the scene behind the surfaces.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 3)]
pub(crate) struct TranslucencyParameters<'a> {
  #[uniform]
  pub lighting: UniformBinding<LightingUniform>,
  #[storage]
  pub exposure: StorageValue<ExposureState>,
  #[texture(d3, float)]
  pub material_lut: GraphTexture,
  #[sampler(filtering)]
  pub lut_sampler: &'a wgpu::Sampler,
  #[include]
  pub sun_maps: SunShadowMapParameters,
  #[uniform]
  pub shadows: UniformBinding<ShadowUniform>,
  /// Comparison sampler of the cascades' maps (`SunPass::get_compare`).
  #[sampler(comparison)]
  pub shadow_compare: &'a wgpu::Sampler,
  /// Scene before any translucent surface, read only where it holds linear light.
  #[texture(d2, float)]
  pub scene_behind: GraphTexture,
}
