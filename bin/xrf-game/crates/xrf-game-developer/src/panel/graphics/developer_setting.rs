use xrf_renderer_contract::RenderSettingField;

/// Game setting as the graphics panel shows and edits it: dotted path and text value as the console writes them
/// (`view.shadows.resolution`, `2048`), and what it takes where the renderer describes it.
#[derive(Clone, Debug, PartialEq)]
pub struct DeveloperSetting {
  pub path: String,
  pub value: String,
  /// What the renderer says it takes, its choices spelled as the console writes them, drawn as a switch, slider or
  /// list; `None` for a setting it does not describe, edited as text.
  pub field: Option<RenderSettingField>,
}
