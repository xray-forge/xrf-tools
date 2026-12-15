use std::sync::Arc;

use xrf_build_info::BuildInfo;
use xrf_game_state::GameSpawnStart;

use crate::load::game_presentation_host::GamePresentationHost;
use crate::load::game_presentation_start::GamePresentationStart;

/// What an opening opens its session from once the tree is mounted: the run's host, the request's spawn as read,
/// presentation's start, read from the spawn before the simulation's read takes it, and the build the run names.
pub(crate) struct GameOpeningStart {
  pub(crate) host: Arc<GamePresentationHost>,
  pub(crate) spawn: GameSpawnStart,
  pub(crate) presentation: GamePresentationStart,
  pub(crate) build: BuildInfo,
}
