use xrf_game_contract::MovementInputKind;

/// Player input sent to the loop.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct GamePlayerSent {
  /// Tick of the latest frame when it was sent; the loop takes the input after it.
  pub(crate) tick: u64,
  /// Kind of the input.
  pub(crate) kind: MovementInputKind,
}
