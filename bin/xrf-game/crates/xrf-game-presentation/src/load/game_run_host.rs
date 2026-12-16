use std::sync::Arc;

use xrf_game_state::GameHost;

use crate::load::game_presentation_host::GamePresentationHost;

/// The run's host, built by its first load and kept for every later game: the game's own (the tree, configs and
/// materials) and presentation's (the audio server, shader overrides and item catalog).
#[derive(Clone)]
pub(crate) struct GameRunHost {
  pub(crate) game: Arc<GameHost>,
  pub(crate) presentation: Arc<GamePresentationHost>,
}
