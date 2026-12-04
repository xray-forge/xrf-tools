use xrf_game_movement::MovementCommand;

/// Ask of a bound key: a movement command, an inventory ask resolved against the latest frame, or a screenshot the
/// developer layer takes first so it works in tools mode.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum GameBindingPress {
  /// Actor movement held, released or switched.
  Movement(MovementCommand),
  /// Take the item looked at, on key down.
  Use,
  /// Drop the item in hand, on key down.
  Drop,
  /// Screenshot on key down.
  Screenshot,
}

impl GameBindingPress {
  /// Returns the movement command, if any.
  pub(crate) fn into_movement(self) -> Option<MovementCommand> {
    match self {
      Self::Movement(command) => Some(command),
      Self::Use | Self::Drop | Self::Screenshot => None,
    }
  }
}
