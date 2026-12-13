use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::game_window_mode::GameWindowMode;

/// Game window settings.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct GameWindowSettings {
  pub mode: GameWindowMode,
  /// Windowed size in display logical units, undescribed and never held: the display bounds it, which the settings do
  /// not know.
  #[setting(skip)]
  pub width: u32,
  #[setting(skip)]
  pub height: u32,
}

impl Default for GameWindowSettings {
  fn default() -> Self {
    Self {
      mode: GameWindowMode::Fullscreen,
      width: 1920,
      height: 1080,
    }
  }
}
