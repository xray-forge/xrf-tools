use std::sync::Arc;

use xrf_game_state::GameSpawnStart;

use crate::load::game_presentation_host::GamePresentationHost;

/// What an opening opens its session from once the tree is mounted: the run's host and the request's spawn as read.
pub(crate) struct GameOpeningStart {
  pub(crate) host: Arc<GamePresentationHost>,
  pub(crate) spawn: GameSpawnStart,
}
