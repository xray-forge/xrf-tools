use xrf_game_movement::MovementCommand;

/// What the player's input asks of play beyond itself: a command for the loop, or a console line run as a key's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum GamePlayerAct {
  /// The actor's own movement command, sent to the game's loop.
  Send(MovementCommand),
  /// A console line run as a key's, as Escape ends a free camera's flight through the line any other way runs.
  RunConsole(&'static str),
}
