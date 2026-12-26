use serde::Serialize;
use xrf_visual::VisualBounds;

use crate::scene::{SceneHelperToolCount, SceneSpawnModelDescription};

/// Extent and counts of a scene's helpers, and the spawn points drawn as models.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SceneHelpersDescription {
  /// Extent of every helper's shapes and icons and of each spawn model's position, in renderer space; absent when the
  /// scene draws no helper and no spawn model.
  pub bounds: Option<VisualBounds>,
  /// Tools helping at least one object, in the editor's tool order; spawn points drawn as models count.
  pub tools: Vec<SceneHelperToolCount>,
  /// Spawn points whose entity's model was found, in spawn point order.
  pub spawn_models: Vec<SceneSpawnModelDescription>,
}
