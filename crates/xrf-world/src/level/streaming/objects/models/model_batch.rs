use xrf_renderer::RenderSpawnLighting;

use crate::level::streaming::objects::models::model_load::ModelLoad;

/// What one batch of visuals read: the models packed of them, and how the level's source lit the objects of its own
/// spawn standing as them.
pub(crate) struct ModelBatch {
  pub models: Vec<ModelLoad>,
  pub lighting: Vec<RenderSpawnLighting>,
}
