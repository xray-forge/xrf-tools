use std::sync::Arc;

use xrf_level_source::LevelEnvironment;

use crate::load::game_load_parts::GameLoadParts;

/// A level the running game's loop entered, as a run showing the game shows it in place of the level left: its name,
/// how many levels it came after, what it is shown by and its environment.
pub struct GameServerEntered<P: GameLoadParts> {
  /// Game graph level name, the game's level from now.
  pub name: String,
  /// Levels it came after.
  pub entered: u32,
  /// What the level is shown by.
  pub level: P::Level,
  /// Level environment for weather; `None` when it does not read.
  pub environment: Option<Arc<LevelEnvironment>>,
}
