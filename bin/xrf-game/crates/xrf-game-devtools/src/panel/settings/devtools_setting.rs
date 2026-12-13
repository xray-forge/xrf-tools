use xrf_setting_schema::SettingField;

/// Game setting as the graphics and audio panels show and edit it: dotted path and value as the console writes them
/// (`view.shadows.resolution`, `2048`), and what it takes where its group's schema describes it.
#[derive(Clone, Debug, PartialEq)]
pub struct DevtoolsSetting {
  pub path: String,
  /// Its value as the console writes it, or `None` while unset, which only one its schema says may be unset is.
  pub value: Option<String>,
  /// What its schema says it takes, its choices spelled as the console writes them, drawn as a switch, slider, list or
  /// value per entry; `None` for a setting no schema describes, edited as text.
  pub field: Option<SettingField>,
}
