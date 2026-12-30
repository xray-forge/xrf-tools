use serde::{Deserialize, Serialize};
use xrf_collections::BTreeMap;

/// Player key bindings that override the tree's `default_controls.ltx`, by the name of the action, such as
/// `sprint_toggle`.
///
/// A binding is an SDL key name (`W`, `Left Shift`) or an X-Ray mouse button (`mouse1`) from the names the game
/// supplies (`Self::KEYS`). An action without one keeps the tree's binding, so mod controls still apply.
///
/// The actions are the game's own and those its definitions declare. The settings know neither, so one of a mod that is
/// not played now stays in the file.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub struct GameBindingSettings {
  keys: BTreeMap<String, String>,
}

impl GameBindingSettings {
  /// Name of the supplied list of key names a binding may take: SDL's keys and X-Ray's mouse buttons.
  pub const KEYS: &'static str = "keys";

  /// Returns the player's key for `action`, or `None` when the tree's binding applies.
  pub fn get(&self, action: &str) -> Option<&str> {
    self.keys.get(action).map(String::as_str)
  }

  /// Returns each bound action with its key, in the order of the names.
  pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
    self.keys.iter().map(|(action, key)| (action.as_str(), key.as_str()))
  }

  /// Binds `action` to `key`, or to the tree's again for `None`.
  pub fn set(&mut self, action: &str, key: Option<String>) {
    match key {
      Some(key) => {
        self.keys.insert(String::from(action), key);
      }
      None => {
        self.keys.remove(action);
      }
    }
  }
}
