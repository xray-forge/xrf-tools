use xrf_renderer_core::{GraphTexture, PassParameters, StorageValue, UniformBinding};

use crate::feature::image::exposure::adaptation::exposure_state::ExposureState;
use crate::pass::frame_lighting::lighting_uniform::LightingUniform;

/// Bindings of a conversion between the scene and its display values: the target it reads, and the lighting and
/// exposure that bound how bright a layer may show.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct DisplayBlendParameters {
  #[texture(d2, unfilterable)]
  pub source: GraphTexture,
  #[uniform]
  pub lighting: UniformBinding<LightingUniform>,
  #[storage]
  pub exposure: StorageValue<ExposureState>,
}
