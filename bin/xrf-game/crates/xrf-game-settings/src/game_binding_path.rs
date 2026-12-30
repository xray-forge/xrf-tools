use xrf_setting_schema::{SettingField, SettingKind, SettingWords};

use crate::game_binding_settings::GameBindingSettings;
use crate::game_settings::GameSettings;

/// Path of a key binding, `input.bindings.<action>` or `input.bindings_secondary.<action>`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GameBindingPath {
  /// Name of the action, in snake case.
  pub action: String,
  /// Whether it is the second key of the action.
  pub is_secondary: bool,
}

impl GameBindingPath {
  /// Group of the main keys.
  const PRIMARY: &'static str = "input.bindings";
  /// Group of the second keys.
  const SECONDARY: &'static str = "input.bindings_secondary";

  /// Reads dotted `path`, in snake or camel case; `None` when it names no binding.
  ///
  /// An action's name starts with a lowercase letter and goes on in letters, digits and underscores.
  pub fn parse(path: &str) -> Option<Self> {
    let (group, action): (&str, &str) = path.rsplit_once(GameSettings::SEPARATOR)?;
    let action: &str = action.trim();
    let is_name: bool = action.starts_with(|first: char| first.is_ascii_lowercase())
      && action
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || character == '_');
    let keys: Vec<String> = GameSettings::list_keys(group);
    let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
    let is_secondary: bool = match GameSettings::format_path(&keys).as_str() {
      Self::PRIMARY => false,
      Self::SECONDARY => true,
      _ => return None,
    };

    is_name.then(|| Self {
      action: SettingWords::format_snake_case(action),
      is_secondary,
    })
  }

  /// Returns the path as the console and the settings file write it.
  pub fn format(&self) -> String {
    let group: &str = if self.is_secondary {
      Self::SECONDARY
    } else {
      Self::PRIMARY
    };

    format!("{group}{}{}", GameSettings::SEPARATOR, self.action)
  }

  /// Describes a binding as the schema describes a setting.
  pub fn describe(&self) -> SettingField {
    let key: &str = if self.is_secondary { "Second key" } else { "Key" };

    SettingField {
      about: format!("{key} of an action by its name, one of the game's own or one its definitions declare."),
      none: Some(String::from("the tree's binding")),
      ..SettingField::from(SettingKind::Supplied {
        list: String::from(GameBindingSettings::KEYS),
      })
    }
  }
}
