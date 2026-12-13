use serde::{Deserialize, Serialize};

/// Player key bindings overriding the tree's (`default_controls.ltx`), one per action, by X-Ray action name (`forward`,
/// `lstrafe`, `sprint_toggle`) and SDL key name (`W`, `Left Shift`) or X-Ray mouse button (`mouse1`). Unset actions keep
/// the tree's binding, so mod controls still apply; the settings file holds only player bindings.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameBindingSettings {
  pub forward: Option<String>,
  pub back: Option<String>,
  pub lstrafe: Option<String>,
  pub rstrafe: Option<String>,
  pub jump: Option<String>,
  pub crouch: Option<String>,
  pub accel: Option<String>,
  pub sprint_toggle: Option<String>,
  pub llookout: Option<String>,
  pub rlookout: Option<String>,
  /// Take the item looked at, bound to F in X-Ray's trees.
  pub r#use: Option<String>,
  /// Drop the item in hand, bound to G in X-Ray's trees.
  pub drop: Option<String>,
  /// Walk and flight toggle, a game-specific action Call of Pripyat leaves unbound.
  pub noclip: Option<String>,
  /// Screenshot, bound to F12 in X-Ray's trees.
  pub screenshot: Option<String>,
  /// Quick save and quick load, bound to F5 and F9 in X-Ray's trees.
  pub quick_save: Option<String>,
  pub quick_load: Option<String>,
  /// The trigger and the sights, bound to the left and right mouse buttons in X-Ray's trees.
  pub wpn_fire: Option<String>,
  pub wpn_zoom: Option<String>,
  /// Reload, and reload with the next ammo type, bound to R and Y in X-Ray's trees.
  pub wpn_reload: Option<String>,
  pub wpn_next: Option<String>,
  /// The fire mode turned forward and back, bound to 0 and 9 in X-Ray's trees.
  pub wpn_firemode_next: Option<String>,
  pub wpn_firemode_prev: Option<String>,
  /// Slots 1 to 6 taken in hand or put away, bound to 1 to 6 in X-Ray's trees; stored by their X-Ray names, which camel
  /// case would run into the digit.
  #[serde(rename = "wpn_1")]
  pub wpn_1: Option<String>,
  #[serde(rename = "wpn_2")]
  pub wpn_2: Option<String>,
  #[serde(rename = "wpn_3")]
  pub wpn_3: Option<String>,
  #[serde(rename = "wpn_4")]
  pub wpn_4: Option<String>,
  #[serde(rename = "wpn_5")]
  pub wpn_5: Option<String>,
  #[serde(rename = "wpn_6")]
  pub wpn_6: Option<String>,
  /// The inventory window opened or closed, bound to I in X-Ray's trees.
  pub inventory: Option<String>,
  /// Quick slots 1 to 4 used, bound to F1 to F4 in X-Ray's trees; stored in camel case keeping the underscore before
  /// the digit, as `wpn_1` is.
  #[serde(rename = "quickUse_1")]
  pub quick_use_1: Option<String>,
  #[serde(rename = "quickUse_2")]
  pub quick_use_2: Option<String>,
  #[serde(rename = "quickUse_3")]
  pub quick_use_3: Option<String>,
  #[serde(rename = "quickUse_4")]
  pub quick_use_4: Option<String>,
}
