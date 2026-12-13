use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::game_binding_settings::GameBindingSettings;

/// Player input settings: mouse sensitivity, whether lean keys toggle, and key overrides, each action's main (`bind`)
/// and second (`bind_sec`) key as X-Ray binds them.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct GameInputSettings {
  /// Look turn in radians per mouse count, in place of X-Ray's `mouse_sens`: above zero, at most 0.1.
  #[setting(min = 0.000_01, max = 0.1)]
  pub sensitivity: f32,
  /// Whether a lean key leans until pressed again instead of while held (`g_lookout_toggle`, off by default).
  pub lookout_toggle: bool,
  /// Undescribed, as are the second keys: a key's name is text, which no kind of the schema holds.
  #[setting(skip)]
  pub bindings: GameBindingSettings,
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
  /// Default sensitivity: 0.0025 rad per count.
  pub const SENSITIVITY: f32 = 0.0025;
}
