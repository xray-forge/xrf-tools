use std::sync::Arc;

use crate::host::game_host::GameHost;
use crate::load::game_load_parts::GameLoadParts;

/// Host of the run, built by its first load and kept for every later game: the game's tree data and the view parts'
/// host.
pub struct GameRunHost<P: GameLoadParts> {
  pub game: Arc<GameHost>,
  pub parts: Arc<P::Host>,
}

/// Shares both hosts, for any parts `P`.
impl<P: GameLoadParts> Clone for GameRunHost<P> {
  fn clone(&self) -> Self {
    Self {
      game: Arc::clone(&self.game),
      parts: Arc::clone(&self.parts),
    }
  }
}
