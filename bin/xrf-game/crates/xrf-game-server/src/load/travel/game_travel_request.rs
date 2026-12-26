use std::sync::Arc;

use crate::load::game_load_parts::GameLoadParts;
use crate::load::preload::game_preload::GamePreload;
use crate::session::game_level_loader::GameLevelLoader;

/// Request to move the running game to graph level `name`; `seed` chooses the loading picture.
pub(crate) struct GameTravelRequest<P: GameLoadParts> {
  pub(crate) levels: GameLevelLoader,
  pub(crate) host: Arc<P::Host>,
  pub(crate) name: String,
  /// Whether the game plays on while the level reads, as for a level still held.
  pub(crate) is_seamless: bool,
  /// Preload of the level still in progress, which the change takes over.
  pub(crate) preload: Option<GamePreload<P>>,
  pub(crate) seed: u64,
}
