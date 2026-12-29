use xrf_renderer_core::{GraphTexture, PassParameters, StorageValue, UniformBinding};

use crate::feature::image::exposure::adaptation::exposure_state::ExposureState;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;

/// Bindings of the refractive drops and splashes beside the rain: the blurred scene they bend, the drop's and the
/// splash's maps and sampler, the depth the bend is checked against, the light of their glint, and the lighting and
/// exposure of the light they scatter.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 2)]
pub(crate) struct RainLookParameters<'a> {
  #[texture(d2, float)]
  pub refracted: GraphTexture,
  #[sampler(filtering)]
  pub refracted_sampler: &'a wgpu::Sampler,
  #[texture(d2, float)]
  pub drop_map: GraphTexture,
  #[texture(d2, float)]
  pub splash_map: GraphTexture,
  #[sampler(filtering)]
  pub map_sampler: &'a wgpu::Sampler,
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[texture(d2, float)]
  pub light_target: GraphTexture,
  #[uniform]
  pub lighting: UniformBinding<LightingUniform>,
  #[storage]
  pub exposure: StorageValue<ExposureState>,
}
