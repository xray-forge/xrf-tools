use xrf_game_state::GameControl;

/// What a click in one of the player's windows asks of the game, whole as the window is read: nothing more is looked up
/// to carry it out.
#[derive(Clone, Debug, PartialEq)]
pub enum GamePlayerAsk {
  /// Tell the player's creature `control`.
  Control(GameControl),
  /// Close the window's screen, by its close button.
  Close,
}
