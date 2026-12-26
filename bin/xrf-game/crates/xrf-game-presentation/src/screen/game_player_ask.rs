use xrf_game_state::GameControl;

/// Request of a click in one of the player's windows, complete without further lookups.
#[derive(Clone, Debug, PartialEq)]
pub enum GamePlayerAsk {
  /// Command to the player's creature.
  Control(GameControl),
  /// Close the window's screen.
  Close,
}
