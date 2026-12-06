/// Setting as the console and settings file write it: dotted snake-case path, such as `view.shadows.resolution`, and
/// text value, such as `2048`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GameSettingEntry {
  pub path: String,
  pub value: String,
}
