use xrf_math::glam::Vec4;
use xrf_renderer_core::{PassParameters, StorageArray, UniformBinding};

use crate::feature::scene::grass::level::grass_model_record::GrassModelRecord;
use crate::feature::scene::grass::wind::grass_wind_uniform::GrassWindUniform;

/// Bindings of the grass's draw beside the textures (`grass/grass`): the sorted items, the models and the sway.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 2)]
pub(crate) struct GrassDrawParameters {
  #[storage]
  pub sorted: StorageArray<Vec4>,
  #[storage]
  pub models: StorageArray<GrassModelRecord>,
  #[uniform]
  pub wind: UniformBinding<GrassWindUniform>,
}
