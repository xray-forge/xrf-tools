use xrf_game_state::GameControl;

/// Request of a click in one of the player's windows, complete without further lookups.
#[derive(Clone, Debug, PartialEq)]
pub enum GamePlayerRequest {
  /// Command to the player's creature.
  Control(GameControl),
  /// Open the item of this raw id to show what is in it, in place of the window's screen.
  Open(u64),
  /// Close the window's screen.
  Close,
}
