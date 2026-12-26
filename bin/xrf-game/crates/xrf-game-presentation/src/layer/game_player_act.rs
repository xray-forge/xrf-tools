use xrf_game_state::GameControl;

/// Effect of the player's input on play.
#[derive(Clone, Debug, PartialEq)]
pub enum GamePlayerAct {
  /// Player's control for the loop, which may refuse it.
  Control(GameControl),
  /// Console line run as a key's, such as Escape ending a free camera flight or the noclip key.
  RunConsole(String),
  /// Opening of the player's inventory.
  OpenInventory,
}
