use serde::Serialize;

use crate::scene::{SceneObjectId, SceneSpawnModel};

/// Spawn point with its entity's model: the object, and the renderer's name for the model, which its load failures
/// carry.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SceneSpawnModelDescription {
  pub object: SceneObjectId,
  pub model: String,
}

impl From<&SceneSpawnModel> for SceneSpawnModelDescription {
  fn from(model: &SceneSpawnModel) -> Self {
    Self {
      object: model.id.clone(),
      model: model.get_model_name(),
    }
  }
}
