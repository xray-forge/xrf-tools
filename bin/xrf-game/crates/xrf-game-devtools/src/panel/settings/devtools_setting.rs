use xrf_setting_schema::{SettingField, SettingValue};

use crate::panel::settings::devtools_setting_choice::DevtoolsSettingChoice;

/// Game setting as the graphics and audio panels show and edit it: its dotted path as the console writes it
/// (`view.shadows.resolution`), its typed value, and what its schema says it takes.
#[derive(Clone, Debug, PartialEq)]
pub struct DevtoolsSetting {
  pub path: String,
  /// Its value, or `None` while unset, which only one its schema says may be unset is.
  pub value: Option<SettingValue>,
  /// What its schema says it takes, drawn as a switch, slider, list or value per entry.
  pub field: SettingField,
  /// The words a choice or a supplied choice takes, each with its label, as the host lists them: empty for any other
  /// kind, and for a supplied choice whose host lists none, which shows its value as text.
  pub choices: Vec<DevtoolsSettingChoice>,
}
