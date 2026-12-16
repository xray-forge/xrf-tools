use xrf_build_info::BuildInfo;
use xrf_game_state::GameSpawnStart;

use crate::load::game_load_parts::GameLoadParts;
use crate::load::opening::game_run_host::GameRunHost;

/// What an opening opens its session from once the tree is mounted: the run's host, the request's spawn as read, the
/// parts' start, read from the spawn before the simulation's read takes it, and the build the run names.
pub(crate) struct GameOpeningStart<P: GameLoadParts> {
  pub(crate) host: GameRunHost<P>,
  pub(crate) spawn: GameSpawnStart,
  pub(crate) start: P::Start,
  pub(crate) build: BuildInfo,
}
