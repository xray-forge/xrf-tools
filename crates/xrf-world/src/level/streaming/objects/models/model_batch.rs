use xrf_renderer_contract::RenderSpawnLighting;

use crate::level::streaming::objects::models::model_load::ModelLoad;

/// Result of one visual batch: packed models and the level source's lighting of spawn objects using them, both empty
/// where the batch could not be read.
#[derive(Default)]
pub(crate) struct ModelBatch {
  /// Visuals it was asked for, some of which may have answered no model.
  pub asked: u32,
  pub models: Vec<ModelLoad>,
  pub lighting: Vec<RenderSpawnLighting>,
}
