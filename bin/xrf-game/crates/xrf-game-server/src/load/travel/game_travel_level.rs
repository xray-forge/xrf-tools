use xrf_game_state::GameLevelEntry;

use crate::flow::game_server_entered::GameServerEntered;
use crate::load::game_load_parts::GameLoadParts;

/// Level a game moves to: the simulated part for the loop to enter, and the notice sent once it did.
pub(crate) struct GameTravelLevel<P: GameLoadParts> {
  pub(crate) entry: GameLevelEntry,
  pub(crate) entered: GameServerEntered<P>,
}
