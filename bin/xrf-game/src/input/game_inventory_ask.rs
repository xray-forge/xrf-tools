use xrf_game_inventory::InventoryCommand;

use crate::screen::game_screen::GameScreen;

/// What an inventory key asks over the latest frame: a command for the loop, or a player's screen opened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum GameInventoryAsk {
  /// A change of the player's inventory sent as its control, which the loop may refuse.
  Command(InventoryCommand),
  /// A screen opened over a game played: the inventory, or the search window over the holder looked at.
  Open(GameScreen),
}
