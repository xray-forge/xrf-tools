/// Main menu row of one difficulty: its presets, the one chosen and what that gives.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UiMainMenuDifficulty {
  pub name: String,
  /// Presets to pick from, in the order they are listed.
  pub presets: Vec<String>,
  /// Preset chosen, one of `presets`.
  pub preset: String,
  /// Values of the difficulty, a line each.
  pub values: Vec<String>,
}
