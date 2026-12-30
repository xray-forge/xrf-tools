use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Player key bindings that override the tree's `default_controls.ltx`, one per X-Ray action, such as `sprint_toggle`.
///
/// A binding is an SDL key name (`W`, `Left Shift`) or an X-Ray mouse button (`mouse1`) from the names the game
/// supplies (`Self::KEYS`). An unset action keeps the tree's binding, so mod controls still apply.
///
/// The numbered actions are stored with the underscore before their digit, which camel case would drop.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct GameBindingSettings {
  /// Key that moves forward; W in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub forward: Option<String>,
  /// Key that moves back; S in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub back: Option<String>,
  /// Key that steps left; A in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub lstrafe: Option<String>,
  /// Key that steps right; D in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub rstrafe: Option<String>,
  /// Key that jumps, or rises in flight; Space in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub jump: Option<String>,
  /// Key that crouches while held, or sinks in flight; Left Ctrl in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub crouch: Option<String>,
  /// Key that slows a run to a walk and a crouch to a low crouch while held, or speeds up flight; Left Shift in X-Ray's
  /// trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub accel: Option<String>,
  /// Key that turns sprinting on or off; X in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub sprint_toggle: Option<String>,
  /// Key that leans left; Q in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub llookout: Option<String>,
  /// Key that leans right; E in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub rlookout: Option<String>,
  /// Key that takes the item or searches the holder looked at; F in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub r#use: Option<String>,
  /// Key that drops the item in hand; G in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub drop: Option<String>,
  /// Key that switches between walking and flight; X-Ray has no such action, so its trees bind none.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub noclip: Option<String>,
  /// Key that takes a screenshot; F12 in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub screenshot: Option<String>,
  /// Key that saves the game as the next quick save; F5 in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub quick_save: Option<String>,
  /// Key that loads the newest quick save; F9 in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub quick_load: Option<String>,
  /// Key that pauses or resumes the game; Pause in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub pause: Option<String>,
  /// Key that pulls the trigger while held; the left mouse button (`mouse1`) in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub wpn_fire: Option<String>,
  /// Key that raises the sights while held; the right mouse button (`mouse2`) in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub wpn_zoom: Option<String>,
  /// Key that reloads the weapon in hand; R in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub wpn_reload: Option<String>,
  /// Key that reloads with the next ammo type carried; Y in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub wpn_next: Option<String>,
  /// Key that switches to the next fire mode; 0 in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub wpn_firemode_next: Option<String>,
  /// Key that switches to the previous fire mode; 9 in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub wpn_firemode_prev: Option<String>,
  /// Key of the slot whose `input_action` is `wpn_1`: takes its item in hand or puts it away; 1 in X-Ray's trees.
  #[serde(rename = "wpn_1")]
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub wpn_1: Option<String>,
  /// Key of the slot whose `input_action` is `wpn_2`: takes its item in hand or puts it away; 2 in X-Ray's trees.
  #[serde(rename = "wpn_2")]
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub wpn_2: Option<String>,
  /// Key of the slot whose `input_action` is `wpn_3`: takes its item in hand or puts it away; 3 in X-Ray's trees.
  #[serde(rename = "wpn_3")]
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub wpn_3: Option<String>,
  /// Key of the slot whose `input_action` is `wpn_4`: takes its item in hand or puts it away; 4 in X-Ray's trees.
  #[serde(rename = "wpn_4")]
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub wpn_4: Option<String>,
  /// Key of the slot whose `input_action` is `wpn_5`: takes its item in hand or puts it away; 5 in X-Ray's trees.
  #[serde(rename = "wpn_5")]
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub wpn_5: Option<String>,
  /// Key of the slot whose `input_action` is `wpn_6`: takes its item in hand or puts it away; 6 in X-Ray's trees.
  #[serde(rename = "wpn_6")]
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub wpn_6: Option<String>,
  /// Key that opens or closes the inventory window; I in X-Ray's trees.
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub inventory: Option<String>,
  /// Key that uses the item of quick slot 1; F1 in X-Ray's trees.
  #[serde(rename = "quickUse_1")]
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub quick_use_1: Option<String>,
  /// Key that uses the item of quick slot 2; F2 in X-Ray's trees.
  #[serde(rename = "quickUse_2")]
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub quick_use_2: Option<String>,
  /// Key that uses the item of quick slot 3; F3 in X-Ray's trees.
  #[serde(rename = "quickUse_3")]
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub quick_use_3: Option<String>,
  /// Key that uses the item of quick slot 4; F4 in X-Ray's trees.
  #[serde(rename = "quickUse_4")]
  #[setting(supplied = Self::KEYS, none = "the tree's binding")]
  pub quick_use_4: Option<String>,
}

impl GameBindingSettings {
  /// Name of the supplied list of key names a binding may take: SDL's keys and X-Ray's mouse buttons.
  pub const KEYS: &'static str = "keys";
}
