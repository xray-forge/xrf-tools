use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Player key bindings overriding the tree's (`default_controls.ltx`), one per action, by X-Ray action name (`forward`,
/// `lstrafe`, `sprint_toggle`) and SDL key name (`W`, `Left Shift`) or X-Ray mouse button (`mouse1`). Unset actions keep
/// the tree's binding, so mod controls still apply; the settings file holds only player bindings. Each is one of the
/// key names the game supplies (`Self::KEYS`).
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct GameBindingSettings {
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub forward: Option<String>,
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub back: Option<String>,
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub lstrafe: Option<String>,
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub rstrafe: Option<String>,
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub jump: Option<String>,
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub crouch: Option<String>,
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub accel: Option<String>,
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub sprint_toggle: Option<String>,
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub llookout: Option<String>,
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub rlookout: Option<String>,
  /// Take the item looked at, bound to F in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub r#use: Option<String>,
  /// Drop the item in hand, bound to G in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub drop: Option<String>,
  /// Walk and flight toggle, a game-specific action Call of Pripyat leaves unbound.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub noclip: Option<String>,
  /// Screenshot, bound to F12 in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub screenshot: Option<String>,
  /// Quick save and quick load, bound to F5 and F9 in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub quick_save: Option<String>,
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub quick_load: Option<String>,
  /// Pause and resume, bound to Pause in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub pause: Option<String>,
  /// The trigger and the sights, bound to the left and right mouse buttons in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub wpn_fire: Option<String>,
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub wpn_zoom: Option<String>,
  /// Reload, and reload with the next ammo type, bound to R and Y in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub wpn_reload: Option<String>,
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub wpn_next: Option<String>,
  /// The fire mode turned forward and back, bound to 0 and 9 in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub wpn_firemode_next: Option<String>,
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub wpn_firemode_prev: Option<String>,
  /// Slots 1 to 6 taken in hand or put away, bound to 1 to 6 in X-Ray's trees; stored by their X-Ray names, which camel
  /// case would run into the digit.
  #[serde(rename = "wpn_1")]
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub wpn_1: Option<String>,
  #[serde(rename = "wpn_2")]
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub wpn_2: Option<String>,
  #[serde(rename = "wpn_3")]
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub wpn_3: Option<String>,
  #[serde(rename = "wpn_4")]
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub wpn_4: Option<String>,
  #[serde(rename = "wpn_5")]
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub wpn_5: Option<String>,
  #[serde(rename = "wpn_6")]
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub wpn_6: Option<String>,
  /// The inventory window opened or closed, bound to I in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub inventory: Option<String>,
  /// Quick slots 1 to 4 used, bound to F1 to F4 in X-Ray's trees; stored in camel case keeping the underscore before
  /// the digit, as `wpn_1` is.
  #[serde(rename = "quickUse_1")]
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub quick_use_1: Option<String>,
  #[serde(rename = "quickUse_2")]
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub quick_use_2: Option<String>,
  #[serde(rename = "quickUse_3")]
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub quick_use_3: Option<String>,
  #[serde(rename = "quickUse_4")]
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub quick_use_4: Option<String>,
}

impl GameBindingSettings {
  /// The name of the list the game supplies a binding's values under: the key names it reads, SDL's and X-Ray's mouse
  /// buttons.
  pub const KEYS: &'static str = "keys";
}
