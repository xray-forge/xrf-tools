use std::sync::Arc;

use xrf_game_contract::MovementHeading;
use xrf_level_source::LevelEnvironment;

use crate::load::game_load_parts::GameLoadParts;

/// A level the running game's loop entered, as a run showing the game shows it in place of the level left: its name,
/// what it is shown by, its environment and where the player faces on arriving.
pub struct GameServerEntered<P: GameLoadParts> {
  /// Game graph level name, the game's level from now.
  pub name: String,
  /// What the level is shown by.
  pub level: P::Level,
  /// Level environment for weather; `None` when it does not read.
  pub environment: Option<Arc<LevelEnvironment>>,
  /// Where the loop faced the player on entering, which the control rotation turns to so the view and the walk agree.
  pub heading: MovementHeading,
}
