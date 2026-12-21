use xrf_math::glam::Vec4;
use xrf_renderer_core::{GraphTexture, PassParameters, StorageArray, StorageArrayMut, UniformBinding};

use crate::feature::scene::grass::grass_uniform::GrassUniform;
use crate::feature::scene::grass::level::grass_model_record::GrassModelRecord;
use crate::feature::weather::wet::puddles::grass_puddles_uniform::GrassPuddlesUniform;

/// A view's ring as every grass pass over it reads it (`grass/ring`, `grass/puddles`): the level's models; a key a cell,
/// its ground's shape and two vectors a cached tuft (`GrassBuild`); what the view plants with; and this frame's puddle
/// sites and where they stand. The planting and the cull bind their lists beside it (`GrassPlantingParameters`), the
/// cards their own (`GrassCardsParameters`), so neither binds the other's: Metal binds a pipeline's stage 29 buffers at
/// most.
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
  /// This frame's puddle sites (`LevelSurface::puddles`), a texel each: its spot in `xy`, its height, its radius or
  /// none.
  #[texture(d2, unfilterable)]
  pub puddles: GraphTexture,
  /// Where the puddle sites stand, which no tuft is planted in: grass does not grow under water.
  #[uniform]
  pub puddle_window: UniformBinding<GrassPuddlesUniform>,
}
