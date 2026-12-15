use xrf_game_contract::MovementInputState;

/// What the loop took by its latest frame: tick and actor input state.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct GamePlayerTaken {
  /// Latest frame tick.
  pub tick: u64,
  /// Actor input state after that tick.
  pub(crate) held: MovementInputState,
}
