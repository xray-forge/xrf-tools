use std::sync::Arc;

use crate::load::game_presentation_host::GamePresentationHost;
use crate::spawn::game_spawn_start::GameSpawnStart;

/// What an opening opens its session from once the tree is mounted: the run's host and the request's spawn as read.
pub(crate) struct GameOpeningStart {
  pub(crate) host: Arc<GamePresentationHost>,
  pub(crate) spawn: GameSpawnStart,
}
