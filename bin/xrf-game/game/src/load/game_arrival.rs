use std::sync::mpsc::Receiver;

use xrf_game_loop::LoopAnswer;

use crate::load::game_travel_level::GameTravelLevel;
use crate::state::game_error::GameError;

/// Level read for a level change and waiting on the loop: shown once the loop entered it.
pub(crate) struct GameArrival {
  pub level: GameTravelLevel,
  /// Loop's answer to the level sent; `None` for one it entered already (a replay).
  pub answer: Option<Receiver<LoopAnswer<GameError>>>,
  /// Levels the arrival comes after, as the loop's frames count them once it entered.
  pub entered: u32,
}
