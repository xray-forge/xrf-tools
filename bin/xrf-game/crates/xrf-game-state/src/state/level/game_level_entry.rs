use crate::state::level::game_level_state::GameLevelState;
use crate::state::level::game_level_visuals::GameLevelVisuals;

/// Level the game moves to, built beside the running game and passed to the loop whole: its state and its visuals.
/// `GameState::apply` finds the player's arrival as the loop enters it.
#[derive(Debug)]
pub struct GameLevelEntry {
  pub level: GameLevelState,
  pub(crate) visuals: GameLevelVisuals,
}

impl GameLevelEntry {
  /// Creates the entry of `level`; bodies and shells are read through the same level's `visuals`.
  pub fn new(level: GameLevelState, visuals: GameLevelVisuals) -> Self {
    Self { level, visuals }
  }
}
