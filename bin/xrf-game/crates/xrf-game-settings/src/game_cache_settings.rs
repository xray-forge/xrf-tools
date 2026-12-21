use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Whether the game keeps what it derives from the tree between runs in its app cache: levels' built collision, the
/// renderer's decoded textures and pipelines, and item pictures. Off, every load derives its data again, and nothing is
/// read from or written to the cache, the data packaged with the game included. Read as the game starts.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct GameCacheSettings {
  /// Whether derived data is read from and kept in the cache; on by default.
  pub is_enabled: bool,
}

impl Default for GameCacheSettings {
  fn default() -> Self {
    Self { is_enabled: true }
  }
}
