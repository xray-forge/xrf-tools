use serde::Serialize;
use xrf_game_presentation::GameStreamedLevel;

/// Level the view holds, in the status read, with its streaming state.
///
/// The state is `loading`, `loaded` (kept beside the shown level) or `active` (shown).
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
