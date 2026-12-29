use xrf_game_state::DifficultyChoice;

/// Preset picked over a game that has not taken it yet, since the menu holds the game.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct GameMainMenuAwaitedPreset {
  pub(crate) preset: String,
  /// Choice the game played when it was picked. The wait ends once the game plays another.
  pub(crate) played: DifficultyChoice,
  /// Whether the game was told, as it is once the menu closes. Another hold may still keep the game from taking it.
  pub(crate) is_sent: bool,
}
