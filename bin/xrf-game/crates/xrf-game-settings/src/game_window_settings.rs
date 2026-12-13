use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::game_window_mode::GameWindowMode;

/// Game window settings.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct GameWindowSettings {
  pub mode: GameWindowMode,
  /// Windowed size in display logical units, from 640 by 360 to 16384 a side.
  #[setting(min = 640, max = 16384)]
  pub width: u32,
  #[setting(min = 360, max = 16384)]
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
