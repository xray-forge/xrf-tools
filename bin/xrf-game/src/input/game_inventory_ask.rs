use xrf_game_state::GameControl;

use crate::screen::game_screen::GameScreen;

/// What an inventory key asks over the latest frame: a control for the loop, or a player's screen opened.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum GameInventoryAsk {
  /// The player's use or a change of its inventory, sent as its control, which the loop may refuse.
  Control(GameControl),
  /// A screen opened over a game played: the inventory.
  Open(GameScreen),
}
