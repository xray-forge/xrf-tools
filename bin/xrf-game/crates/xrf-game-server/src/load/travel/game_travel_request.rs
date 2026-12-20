use std::sync::Arc;

use crate::load::game_load_parts::GameLoadParts;
use crate::session::game_level_loader::GameLevelLoader;

/// A level change asked of the running game: graph level `name`, read with the game's `levels` and the parts' run
/// `host`, its loading picture picked by `seed`.
pub(crate) struct GameTravelRequest<P: GameLoadParts> {
  pub(crate) levels: GameLevelLoader,
  pub(crate) host: Arc<P::Host>,
  pub(crate) name: String,
  /// Whether the game plays on while the level reads, as for a level the world still holds.
  pub(crate) is_seamless: bool,
  pub(crate) seed: u64,
}
