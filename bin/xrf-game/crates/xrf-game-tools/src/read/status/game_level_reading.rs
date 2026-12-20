use serde::Serialize;
use xrf_game_presentation::GameStreamedLevel;

/// A level the view holds, as the status read gives it: its name and how far it has streamed, `loading`, `loaded`
/// (kept loaded beside the level shown, settled) or `active` (shown, settled).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameLevelReading<'a> {
  pub(crate) name: &'a str,
  pub(crate) state: &'static str,
}

impl<'a> GameLevelReading<'a> {
  /// Creates the reading of `level`.
  pub(crate) fn of(level: &'a GameStreamedLevel) -> Self {
    Self {
      name: &level.name,
      state: level.state.get_name(),
    }
  }
}
