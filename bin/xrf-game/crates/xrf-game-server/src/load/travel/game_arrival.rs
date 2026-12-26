use std::sync::mpsc::Receiver;

use xrf_game_loop::LoopAnswer;
use xrf_game_state::GameError;

use crate::flow::game_server_entered::GameServerEntered;
use crate::load::game_load_parts::GameLoadParts;

/// Level sent to the loop, entered once the loop answers that it took it.
pub(crate) struct GameArrival<P: GameLoadParts> {
  /// Notice sent once the loop took the level.
  pub(crate) entered: GameServerEntered<P>,
  pub(crate) answer: Receiver<LoopAnswer<GameError>>,
}
