/// Setting as the console and settings file write it: a dotted snake-case path, such as `view.shadows.resolution`, and
/// its value as text, such as `2048`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GameSettingEntry {
  pub path: String,
  pub value: String,
}
