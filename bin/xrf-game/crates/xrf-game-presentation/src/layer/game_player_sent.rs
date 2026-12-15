use xrf_game_contract::MovementInputKind;

/// Player input taken into the loop channel, with the latest frame tick at send time, which bounds the taking tick.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct GamePlayerSent {
  /// Latest frame tick at send time.
  pub(crate) tick: u64,
  /// Input kind.
  pub(crate) kind: MovementInputKind,
}
