use std::sync::Arc;

use xrf_game_state::GameLevelEntry;
use xrf_level_source::LevelEnvironment;
use xrf_world::WorldLevelSource;

/// Level a game travels to, read beside the running game: its world source and environment for presentation, and the
/// simulated level for the loop to enter, `None` when the loop entered it already (a replay).
pub(crate) struct GameTravelLevel {
  /// Game graph level name, as screenshots and the status name the shown level.
  pub(crate) name: String,
  pub(crate) source: Arc<dyn WorldLevelSource>,
  /// Level environment for weather presentation; `None` when it does not read.
  pub(crate) environment: Option<Arc<LevelEnvironment>>,
  pub(crate) entry: Option<GameLevelEntry>,
}
