/// Game setting as the graphics panel shows and edits it: dotted path and text value as the console writes them
/// (`view.shadows.resolution`, `2048`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeveloperSetting {
  pub path: String,
  pub value: String,
}
