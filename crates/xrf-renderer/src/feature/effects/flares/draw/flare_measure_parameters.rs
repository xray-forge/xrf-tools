use xrf_renderer_core::{GraphTexture, PassParameters, StorageValueMut, UniformBinding};

use crate::feature::effects::flares::flare_uniform::FlareUniform;
use crate::feature::lighting::shadows::cascades::sun_shadow_map_parameters::SunShadowMapParameters;
use crate::feature::lighting::shadows::shadow_uniform::ShadowUniform;

/// Bindings of the sun's visibility measure: the lens flare, its eased visibility, the frame's depth for rays on
/// screen, and the sun's shadow for rays off it.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct FlareMeasureParameters<'a> {
  #[uniform]
  pub flares: UniformBinding<FlareUniform>,
  #[storage]
  pub state: StorageValueMut<[f32; 4]>,
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[include]
  pub sun_maps: SunShadowMapParameters,
  #[uniform]
  pub shadows: UniformBinding<ShadowUniform>,
  /// Comparison sampler of the cascades' maps (`SunPass::get_compare`).
  #[sampler(comparison)]
  pub shadow_compare: &'a wgpu::Sampler,
}
