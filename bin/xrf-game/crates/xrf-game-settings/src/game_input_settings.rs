use serde::{Deserialize, Serialize};

use crate::game_binding_settings::GameBindingSettings;

/// Player input settings: mouse sensitivity, whether lean keys toggle, and key overrides, each action's main (`bind`)
/// and second (`bind_sec`) key as X-Ray binds them.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameInputSettings {
  /// Look turn in radians per mouse count, in place of X-Ray's `mouse_sens`.
  pub sensitivity: f32,
  /// Whether a lean key leans until pressed again instead of while held (`g_lookout_toggle`, off by default).
  pub lookout_toggle: bool,
  pub bindings: GameBindingSettings,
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

  /// Sensitivity bounds: above zero, at most 0.1 rad per count.
  const SENSITIVITY_BOUNDS: [f32; 2] = [0.000_01, 0.1];

  /// Clamps the sensitivity to its bounds.
  pub fn hold_to_bounds(&mut self) {
    let [lowest, highest] = Self::SENSITIVITY_BOUNDS;

    self.sensitivity = self.sensitivity.clamp(lowest, highest);
  }
}
