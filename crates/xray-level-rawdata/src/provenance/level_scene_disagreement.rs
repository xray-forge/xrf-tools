use serde::{Deserialize, Serialize};

/// Object on which the game spawn and `level.spawn` disagree, past the fields xrAI fills in.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSceneDisagreement {
  pub object: String,
  /// Difference found: only one of the two holds the object, or their spawn packets differ.
  pub reason: String,
}
