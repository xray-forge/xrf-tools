use xrf_collections::BTreeMap;
use xrf_game_state::DifficultyChoice;

/// What the running game plays of one difficulty.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct GameDifficultyReport {
  /// Name of its definition.
  pub(crate) difficulty: String,
  pub(crate) choice: DifficultyChoice,
  /// Values written in the preset, with those set by hand in their place or beside them, by their paths.
  pub(crate) values: BTreeMap<String, String>,
  /// Names of its presets, in the order of the definition.
  pub(crate) presets: Vec<String>,
}
