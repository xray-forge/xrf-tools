use serde::{Deserialize, Serialize};
use serde_json::Value;
use xrf_collections::BTreeMap;

/// Setting of the game.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameSettingDescription {
  /// Dotted path that the settings file and the console write (`view.shadows.resolution`).
  pub name: String,
  /// Explanation of what it changes.
  pub about: String,
  /// JSON Schema of its value. The game holds a number past its bounds to the nearest one.
  pub schema: Value,
  /// Meaning of the value `none`, which unsets the setting; null when it is always set.
  pub unset: Option<String>,
  /// Default in each preset, by the preset's name, as the settings file writes it.
  pub defaults: BTreeMap<String, String>,
}
