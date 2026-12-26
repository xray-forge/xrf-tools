use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum GameWindowMode {
  /// Framed, movable and resizable window at the configured size.
  Windowed,
  /// Borderless window over the whole display in its mode.
  #[default]
  Fullscreen,
}
