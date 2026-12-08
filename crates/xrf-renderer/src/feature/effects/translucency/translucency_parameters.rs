use xrf_renderer_core::{GraphTexture, PassParameters, StorageValue, UniformBinding};

use crate::feature::image::exposure::adaptation::exposure_state::ExposureState;
use crate::feature::lighting::shadows::cascades::sun_shadow_map_parameters::SunShadowMapParameters;
use crate::feature::lighting::shadows::shadow_uniform::ShadowUniform;
use crate::pass::frame_lighting::lighting_uniform::LightingUniform;

/// What the translucent surfaces read beside their textures: the frame's lighting and exposure, the material table, and
/// the sun's shadow cascades.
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
  /// The comparison the cascades' maps are filtered through (`SunPass::get_compare`).
  #[sampler(comparison)]
  pub shadow_compare: &'a wgpu::Sampler,
}
