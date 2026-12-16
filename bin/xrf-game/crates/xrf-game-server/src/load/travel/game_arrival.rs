use std::sync::mpsc::Receiver;

use xrf_game_loop::LoopAnswer;
use xrf_game_state::GameError;

use crate::load::game_load_parts::GameLoadParts;
use crate::load::travel::game_travel_level::GameTravelLevel;

/// Level read for a level change and waiting on the loop: entered once the loop took it.
pub(crate) struct GameArrival<P: GameLoadParts> {
  pub(crate) level: GameTravelLevel<P>,
  /// Loop's answer to the level sent; `None` for one it entered already (a replay).
  pub(crate) answer: Option<Receiver<LoopAnswer<GameError>>>,
  /// Levels the arrival comes after, as the loop's frames count them once it entered.
  pub(crate) entered: u32,
}
