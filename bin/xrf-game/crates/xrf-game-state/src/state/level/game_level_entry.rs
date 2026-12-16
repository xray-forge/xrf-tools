use crate::state::level::game_level_state::GameLevelState;
use crate::state::level::game_level_visuals::GameLevelVisuals;

/// Level the game moves to, built beside the running game and handed to the loop whole: its state, whose name a
/// recording keeps the change by, and its visuals, which the caches read through once it is entered. Where the player
/// arrives on it is the loop's to find as it enters (`GameState::apply`).
#[derive(Debug)]
pub struct GameLevelEntry {
  pub level: GameLevelState,
  pub(crate) visuals: GameLevelVisuals,
}

impl GameLevelEntry {
  /// Creates the entry of the level stepped as `level`, its bodies and shells read through `visuals`, the same level's.
  pub fn new(level: GameLevelState, visuals: GameLevelVisuals) -> Self {
    Self { level, visuals }
  }
}
