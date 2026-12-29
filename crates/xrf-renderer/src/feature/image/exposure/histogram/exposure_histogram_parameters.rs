use xrf_renderer_core::{
  GraphTexture, PassParameters, ShaderAtomicU32, StorageArrayMut, StorageValueMut, UniformBinding,
};

use crate::feature::image::exposure::exposure_buffer::ExposureBuffer;
use crate::feature::image::exposure::histogram::exposure_histogram_uniform::ExposureHistogramUniform;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;

/// Parameters of linear lighting's exposure: the drawn scene and its depth, the exposure's state, the histogram's bins
/// and settings, and the lighting, whose light unit and display the engine's meter needs at the authored levels.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 0)]
pub(crate) struct ExposureHistogramParameters {
  #[texture(d2, unfilterable)]
  pub scene: GraphTexture,
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[storage]
  pub state: StorageValueMut<ExposureBuffer>,
  #[storage]
  pub bins: StorageArrayMut<ShaderAtomicU32>,
  #[uniform]
  pub params: UniformBinding<ExposureHistogramUniform>,
  #[uniform]
  pub lighting: UniformBinding<LightingUniform>,
}
