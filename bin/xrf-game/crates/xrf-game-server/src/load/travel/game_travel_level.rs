use xrf_game_state::GameLevelEntry;

use crate::flow::game_server_entered::GameServerEntered;
use crate::load::game_load_parts::GameLoadParts;

/// Level a game travels to, read beside the running game: the simulated level for the loop to enter, and what the run
/// is told once it did.
pub(crate) struct GameTravelLevel<P: GameLoadParts> {
  pub(crate) entry: GameLevelEntry,
  pub(crate) entered: GameServerEntered<P>,
}
