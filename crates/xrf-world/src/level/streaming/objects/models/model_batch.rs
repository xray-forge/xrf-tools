use xrf_renderer::RenderSpawnLighting;

use crate::level::streaming::objects::models::model_load::ModelLoad;

/// Result of one visual batch: packed models and the level source's lighting of spawn objects using them.
pub(crate) struct ModelBatch {
  pub models: Vec<ModelLoad>,
  pub lighting: Vec<RenderSpawnLighting>,
}
