use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::game_window_mode::GameWindowMode;

/// Game window settings.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct GameWindowSettings {
  /// Display mode of the window, either framed or borderless over the whole display.
  pub mode: GameWindowMode,
  /// Width of the framed window, in display logical units.
  #[setting(min = 640, max = 16384)]
  pub width: u32,
  /// Height of the framed window, in display logical units.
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
