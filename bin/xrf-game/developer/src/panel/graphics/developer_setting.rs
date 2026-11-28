/// One of the game's settings as the graphics panel shows and edits it: its dotted path and its value as text, as the
/// console writes them (`view.shadows.resolution`, `2048`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeveloperSetting {
  pub path: String,
  pub value: String,
}
