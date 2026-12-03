use std::sync::Arc;

use xrf_level_source::LevelEnvironment;
use xrf_world::WorldLevelSource;

use crate::state::game_level_entry::GameLevelEntry;

/// Level a game travels to, read beside the running game: its world source and environment for presentation, and the
/// simulated level for the loop to enter, `None` when the loop entered it already (a replay).
pub(crate) struct GameTravelLevel {
  /// Game graph level name, as screenshots and the status name the shown level.
  pub name: String,
  pub source: Arc<dyn WorldLevelSource>,
  /// Level environment for weather presentation; `None` when it does not read.
  pub environment: Option<Arc<LevelEnvironment>>,
  pub entry: Option<GameLevelEntry>,
}
