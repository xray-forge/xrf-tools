use xrf_renderer_core::{GraphTexture, PassParameters, StorageValue, UniformBinding};

use crate::feature::image::exposure::adaptation::exposure_state::ExposureState;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;

/// Bindings that lay a layer of display values over the scene in place: the scene, the layer, and the lighting and
/// exposure that bound how bright the layer may show.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct DisplayBlendParameters {
  #[storage_texture(d2, rgba16float, read_write)]
  pub scene: GraphTexture,
  #[texture(d2, unfilterable)]
  pub layer: GraphTexture,
  #[uniform]
  pub lighting: UniformBinding<LightingUniform>,
  #[storage]
  pub exposure: StorageValue<ExposureState>,
}
