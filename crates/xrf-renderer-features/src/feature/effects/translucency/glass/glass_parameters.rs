use xrf_renderer_core::{GraphTexture, PassParameters, StorageValue, UniformBinding};

use crate::feature::effects::translucency::glass::glass_uniform::GlassUniform;
use crate::feature::image::exposure::adaptation::exposure_state::ExposureState;
use crate::feature::lighting::shadows::cascades::sun_shadow_map_parameters::SunShadowMapParameters;
use crate::feature::lighting::shadows::shadow_uniform::ShadowUniform;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;

/// Bindings of the refractive glass beside its textures: the frame's lighting and exposure, the material table, the
/// sun's shadow cascades, the glass strengths, and the frame before the glass with its depth.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 3)]
pub(crate) struct GlassParameters<'a> {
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
  #[uniform]
  pub glass: UniformBinding<GlassUniform>,
  #[texture(d2, float)]
  pub glass_scene: GraphTexture,
  #[sampler(filtering)]
  pub scene_sampler: &'a wgpu::Sampler,
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  /// Comparison sampler of the cascades' maps (`SunPass::get_compare`).
  #[sampler(comparison)]
  pub shadow_compare: &'a wgpu::Sampler,
}
