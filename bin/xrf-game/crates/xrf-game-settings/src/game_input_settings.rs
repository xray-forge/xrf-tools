use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::game_binding_settings::GameBindingSettings;

/// Player input settings: mouse sensitivity, lean mode, and each action's main (`bind`) and second (`bind_sec`) key.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct GameInputSettings {
  /// Look turn in radians per mouse count, above 0 and at most 0.1; replaces X-Ray's `mouse_sens`.
  #[setting(min = 0.000_01, max = 0.1)]
  pub sensitivity: f32,
  /// Whether a lean key toggles the lean instead of leaning while held (`g_lookout_toggle`); off by default.
  pub lookout_toggle: bool,
  /// Main keys. `GameSettings` reads and writes them by their paths, as the schema has a fixed set of settings.
  #[setting(skip)]
  pub bindings: GameBindingSettings,
  /// Second keys.
  #[setting(skip)]
  pub bindings_secondary: GameBindingSettings,
}

impl Default for GameInputSettings {
  fn default() -> Self {
    Self {
      sensitivity: Self::SENSITIVITY,
      lookout_toggle: false,
      bindings: GameBindingSettings::default(),
      bindings_secondary: GameBindingSettings::default(),
    }
  }
}

impl GameInputSettings {
  /// Default sensitivity, in radians per mouse count.
  pub const SENSITIVITY: f32 = 0.0025;
}
