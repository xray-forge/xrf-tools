use xrf_setting_schema::SettingSchema;

use crate::game_setting_override::GameSettingOverride;
use crate::game_settings::GameSettings;

impl GameSettings {
  /// Text of an unset optional setting, as the file and the console write it.
  pub const UNSET: &'static str = "none";

  /// Applies `overrides` in order, each set as the console sets it (`set_entry`), a list replaced whole, and holds the
  /// result to its bounds, overridden or not. Unknown paths and refused values are logged and left out, so a typo never
  /// stops the game.
  pub(crate) fn merge(mut self, overrides: &[GameSettingOverride]) -> Self {
    for over in overrides {
      match self.set_entry(&over.path, &over.value) {
        Ok(_) => log::info!("Setting '{}' = '{}' ({})", over.path, over.value, over.origin),
        Err(reason) => log::warn!("Setting '{}' ({}) left out: {reason}", over.path, over.origin),
      }
    }

    self.hold_to_bounds();

    self
  }
}
