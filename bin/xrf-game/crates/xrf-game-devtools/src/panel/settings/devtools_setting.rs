use xrf_setting_schema::SettingField;

/// Game setting as the graphics and audio panels show and edit it: dotted path and value as the console writes them
/// (`view.shadows.resolution`, `2048`), and what its group's schema says it takes. A setting no schema describes is
/// not one a panel lists.
#[derive(Clone, Debug, PartialEq)]
pub struct DevtoolsSetting {
  pub path: String,
  /// Its value as the console writes it, or `None` while unset, which only one its schema says may be unset is.
  pub value: Option<String>,
  /// What its schema says it takes, its choices spelled as the console writes them, drawn as a switch, slider, list or
  /// value per entry.
  pub field: SettingField,
}
