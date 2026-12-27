use serde::{Deserialize, Serialize};

use crate::description::setting::game_setting_description::GameSettingDescription;

/// Settings of the game, with the presets their defaults come from.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameSettingsDescription {
  /// Names of the presets, lowest first.
  pub presets: Vec<String>,
  /// Preset used when none is chosen.
  pub default_preset: String,
  /// Every setting, in the order the game declares them.
  pub settings: Vec<GameSettingDescription>,
}
