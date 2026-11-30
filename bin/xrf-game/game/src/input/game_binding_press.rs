use xrf_game_movement::MovementCommand;

/// What a bound key asks as the platform delivers it: a command for the actor's movement, or a screenshot, which the
/// developer layer takes before any layer under it so the key works in tools mode too.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum GameBindingPress {
  /// The actor's movement, held, let go or switched.
  Movement(MovementCommand),
  /// A screenshot, asked once as the key goes down.
  Screenshot,
}

impl GameBindingPress {
  /// The movement command it asks, none for a press that moves nothing.
  pub(crate) fn into_movement(self) -> Option<MovementCommand> {
    match self {
      Self::Movement(command) => Some(command),
      Self::Screenshot => None,
    }
  }
}
