use xrf_game_movement::MovementCommand;

/// Ask of a bound key: a movement command, or a screenshot the developer layer takes first so it works in tools mode.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum GameBindingPress {
  /// Actor movement held, released or switched.
  Movement(MovementCommand),
  /// Screenshot on key down.
  Screenshot,
}

impl GameBindingPress {
  /// Returns the movement command, if any.
  pub(crate) fn into_movement(self) -> Option<MovementCommand> {
    match self {
      Self::Movement(command) => Some(command),
      Self::Screenshot => None,
    }
  }
}
