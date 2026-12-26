use xrf_math::glam::Vec4;
use xrf_renderer_core::{GraphTexture, PassParameters, StorageArray, StorageArrayMut, UniformBinding};

use crate::feature::scene::grass::grass_uniform::GrassUniform;
use crate::feature::scene::grass::level::grass_model_record::GrassModelRecord;
use crate::feature::weather::wet::puddles::grass_puddles_uniform::GrassPuddlesUniform;

/// Bindings of a view's ring for every grass pass (`grass/ring`, `grass/puddles`): the level's models, the ring
/// (`GrassBuild`), the planting's settings, and this frame's puddles.
///
/// The planting and the cards each bind their own lists beside it (`GrassPlantingParameters`, `GrassCardsParameters`),
/// since Metal allows a pipeline's stage at most 29 buffers.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 0)]
pub(crate) struct GrassRingParameters {
  #[storage]
  pub models: StorageArray<GrassModelRecord>,
  #[storage]
  pub keys: StorageArrayMut<u32>,
  #[storage]
  pub shapes: StorageArrayMut<Vec4>,
  #[storage]
  pub cached: StorageArrayMut<Vec4>,
  #[uniform]
  pub params: UniformBinding<GrassUniform>,
  /// This frame's puddle sites (`LevelSurface::puddles`), one a texel: its place in `xy`, its height, and its radius, 0
  /// for none.
  #[texture(d2, unfilterable)]
  pub puddles: GraphTexture,
  /// Placement of the puddle sites, where no tuft is planted.
  #[uniform]
  pub puddle_window: UniformBinding<GrassPuddlesUniform>,
}
