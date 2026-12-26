use serde::{Deserialize, Serialize};

/// Tree model replaced by a library tree.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSceneTreeMatch {
  /// Reference the decompiled model would have had.
  pub model: String,
  /// Reference of the library tree.
  pub reference: String,
  /// Share of the tree's rendered area found in the model, from 0 to 1.
  pub coverage: f64,
  /// Root mean square distance, in metres, between the tree's corners and the model's.
  pub error: f64,
}
