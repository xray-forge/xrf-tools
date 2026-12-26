use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// App cache of the data the game derives from the tree, read as the game starts.
///
/// It keeps built level collision, decoded textures, pipelines and item pictures between runs. When off, every load
/// derives its data again, and neither the cache nor the data packaged with the game is used.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct GameCacheSettings {
  /// Whether derived data is read from and written to the cache; on by default.
  pub is_enabled: bool,
}

impl Default for GameCacheSettings {
  fn default() -> Self {
    Self { is_enabled: true }
  }
}
