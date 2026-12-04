use serde::{Deserialize, Serialize};

/// Player key bindings overriding the tree's (`default_controls.ltx`), one per action, by X-Ray action name (`forward`,
/// `lstrafe`, `sprint_toggle`) and SDL key name (`W`, `Left Shift`). Unset actions keep the tree's binding, so mod
/// controls still apply; the settings file holds only player bindings.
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
}
