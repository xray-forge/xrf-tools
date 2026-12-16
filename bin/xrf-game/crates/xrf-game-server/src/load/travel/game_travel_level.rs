use std::sync::Arc;

use xrf_game_state::GameLevelEntry;
use xrf_level_source::LevelEnvironment;

use crate::load::game_load_parts::GameLoadParts;

/// Level a game travels to, read beside the running game: what it is shown by and its environment, and the simulated
/// level for the loop to enter, `None` when the loop entered it already (a replay).
pub(crate) struct GameTravelLevel<P: GameLoadParts> {
  /// Game graph level name, as screenshots and the status name the shown level.
  pub(crate) name: String,
  /// What the level is shown by.
  pub(crate) level: P::Level,
  /// Level environment for weather; `None` when it does not read.
  pub(crate) environment: Option<Arc<LevelEnvironment>>,
  pub(crate) entry: Option<GameLevelEntry>,
}
