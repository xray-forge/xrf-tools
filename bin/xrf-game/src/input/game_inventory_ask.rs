use xrf_game_state::GameControl;

/// What an inventory key asks over the latest frame: a control for the loop, or the player's inventory opened.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum GameInventoryAsk {
  /// The player's use or a change of its inventory, sent as its control, which the loop may refuse.
  Control(GameControl),
  /// The inventory window opened over a game played.
  OpenInventory,
}
