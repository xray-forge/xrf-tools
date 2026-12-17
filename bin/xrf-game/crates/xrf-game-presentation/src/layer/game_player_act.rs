use xrf_game_state::GameControl;

/// Player input effect on play: a command for the loop, a console line run as a key's or a window opened.
#[derive(Clone, Debug, PartialEq)]
pub enum GamePlayerAct {
  /// The player's control for the loop, which may refuse it.
  Control(GameControl),
  /// Console line run as a key's, as Escape ends a free camera flight and the noclip key switches the movement.
  RunConsole(String),
  /// The player's inventory opened over the game played.
  OpenInventory,
}
