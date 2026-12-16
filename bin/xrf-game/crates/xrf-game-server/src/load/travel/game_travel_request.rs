use std::sync::Arc;

use xrf_game_state::GameLevelLoader;

use crate::load::game_load_parts::GameLoadParts;

/// A level change asked of the running game: graph level `name`, read with the game's `levels` and the parts' run
/// `host`, its simulated part too unless the loop `entered` it already, its loading picture picked by `seed`.
pub(crate) struct GameTravelRequest<P: GameLoadParts> {
  pub(crate) levels: GameLevelLoader,
  pub(crate) host: Arc<P::Host>,
  pub(crate) name: String,
  /// Levels the one read comes after when the loop entered it already (a replay); `None` when the game enters it.
  pub(crate) entered: Option<u32>,
  pub(crate) seed: u64,
}
