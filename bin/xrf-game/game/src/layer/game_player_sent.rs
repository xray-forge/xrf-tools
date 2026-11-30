use xrf_game_movement::MovementInputKind;

/// An input the player's layer sent the loop that the loop took into its channel: what it asked, and the latest frame's
/// tick read once it was sent, which bounds the tick that takes it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct GamePlayerSent {
  /// The latest frame's tick read once the input was sent.
  pub tick: u64,
  /// What it asked.
  pub kind: MovementInputKind,
}
