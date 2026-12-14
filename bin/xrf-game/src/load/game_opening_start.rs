use std::sync::Arc;

use xrf_game_state::GameSpawnStart;

use crate::load::game_presentation_host::GamePresentationHost;
use crate::load::game_presentation_start::GamePresentationStart;

/// What an opening opens its session from once the tree is mounted: the run's host, the request's spawn as read, and
/// presentation's start, read from the spawn before the simulation's read takes it.
pub(crate) struct GameOpeningStart {
  pub(crate) host: Arc<GamePresentationHost>,
  pub(crate) spawn: GameSpawnStart,
  pub(crate) presentation: GamePresentationStart,
}
