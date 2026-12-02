use xrf_game_movement::MovementCommand;

/// Player input effect on play: a loop command or a console line run as a key's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum GamePlayerAct {
  /// Actor movement command for the loop.
  Send(MovementCommand),
  /// Console line run as a key's, as Escape ends a free camera flight.
  RunConsole(&'static str),
}
