use xrf_game_contract::MovementHeading;
use xrf_game_movement::MovementInput;

/// Player input effect on play: a loop command or a console line run as a key's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum GamePlayerAct {
  /// Actor input for the loop, sent as the player's control.
  Input(MovementInput),
  /// The heading the view faces, sent as the player's control.
  Face(MovementHeading),
  /// The noclip toggle, sent as a world command.
  Noclip,
  /// Console line run as a key's, as Escape ends a free camera flight.
  RunConsole(&'static str),
}
