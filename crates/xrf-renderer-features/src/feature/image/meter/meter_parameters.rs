use xrf_renderer_core::{GraphTexture, PassParameters, StorageValue, StorageValueMut, UniformBinding};

use crate::feature::image::exposure::adaptation::exposure_state::ExposureState;
use crate::feature::image::meter::meter_sample::MeterSample;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;

/// Parameters of the spot meter: the finished scene, the G-buffer's albedo, the accumulated direct light, the depth,
/// the frame's lighting and exposure, and the sample to write.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct MeterParameters {
  #[texture(d2, unfilterable)]
  pub scene: GraphTexture,
  #[texture(d2, unfilterable)]
  pub albedo_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub light_target: GraphTexture,
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[uniform]
  pub lighting: UniformBinding<LightingUniform>,
  #[storage]
  pub exposure: StorageValue<ExposureState>,
  #[storage]
  pub sample: StorageValueMut<MeterSample>,
}
