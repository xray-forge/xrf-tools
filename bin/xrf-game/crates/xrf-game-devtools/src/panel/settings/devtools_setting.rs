use xrf_setting_schema::SettingField;

/// Game setting as the graphics panel shows and edits it: dotted path and text value as the console writes them
/// (`view.shadows.resolution`, `2048`), and what it takes where its group's schema describes it.
#[derive(Clone, Debug, PartialEq)]
pub struct DevtoolsSetting {
  pub path: String,
  pub value: String,
  /// What its schema says it takes, its choices spelled as the console writes them, drawn as a switch, slider or
  /// list; `None` for a setting no schema describes, edited as text.
  pub field: Option<SettingField>,
}
