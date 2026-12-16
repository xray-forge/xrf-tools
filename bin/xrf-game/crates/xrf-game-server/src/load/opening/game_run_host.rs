use std::sync::Arc;

use crate::host::game_host::GameHost;
use crate::load::game_load_parts::GameLoadParts;

/// The run's host, built by its first load and kept for every later game: the game's own (the tree, configs and
/// materials) and the parts a run showing the game reads beside it (`GameLoadParts::Host`).
pub struct GameRunHost<P: GameLoadParts> {
  pub game: Arc<GameHost>,
  pub parts: Arc<P::Host>,
}

/// Shares both halves, whatever the parts are.
impl<P: GameLoadParts> Clone for GameRunHost<P> {
  fn clone(&self) -> Self {
    Self {
      game: Arc::clone(&self.game),
      parts: Arc::clone(&self.parts),
    }
  }
}
