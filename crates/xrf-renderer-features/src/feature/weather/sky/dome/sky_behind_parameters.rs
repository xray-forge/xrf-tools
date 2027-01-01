use xrf_renderer_core::{GraphTexture, PassParameters, StorageValue, UniformBinding};

use crate::feature::image::exposure::adaptation::exposure_state::ExposureState;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;

/// Inputs of the sky behind the fog: the lighting, the exposure, the haze map, and the frame's depth, by which the fog
/// reveals the sky.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct SkyBehindParameters {
  #[uniform]
  pub lighting: UniformBinding<LightingUniform>,
  #[storage]
  pub exposure: StorageValue<ExposureState>,
  #[texture(d2, float)]
  pub haze_map: GraphTexture,
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
}
