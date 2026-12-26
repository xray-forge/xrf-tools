use xrf_math::glam::Vec4;
use xrf_renderer_core::{PassParameters, StorageArray, StorageArrayMut};

use crate::feature::scene::grass::level::grass_model_record::GrassModelRecord;

/// Bindings of the grass's colour pass: the detail models, and each one's average colour with the share of its texture
/// that is solid.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 0)]
pub(crate) struct GrassColourParameters {
  #[storage]
  pub grass_models: StorageArray<GrassModelRecord>,
  #[storage]
  pub grass_colours: StorageArrayMut<Vec4>,
}
