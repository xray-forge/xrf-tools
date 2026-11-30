use xrf_game_movement::MovementInputState;

/// What the loop took by its latest frame, as the player's input reads it: the frame's tick and what the actor held
/// after it.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct GamePlayerTaken {
  /// The latest frame's tick.
  pub tick: u64,
  /// What the actor held after that tick.
  pub held: MovementInputState,
}
