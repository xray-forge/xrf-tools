use crate::host::game_file_system::GameFileSystem;
use crate::level::game_level::GameLevel;
use crate::level::game_level_visuals::GameLevelVisuals;
use crate::state::game_level_state::GameLevelState;

/// Level the game moves to, built beside the running game and handed to the loop whole: its state, whose name a
/// recording keeps the change by, and its visuals, which the caches read through once it is entered. Where the player
/// arrives on it is the loop's to find as it enters (`GameState::apply`).
#[derive(Debug)]
pub struct GameLevelEntry {
  pub level: GameLevelState,
  pub(crate) visuals: GameLevelVisuals,
}

impl GameLevelEntry {
  /// Creates the entry of `level`'s state, its visuals read through `opened`, the same level opened from `tree`, so
  /// they share the opened level's one cache of its visuals with its drawn source.
  pub fn new(level: GameLevelState, opened: &GameLevel, tree: &GameFileSystem) -> Self {
    Self {
      level,
      visuals: GameLevelVisuals::of_level(opened, tree),
    }
  }
}
