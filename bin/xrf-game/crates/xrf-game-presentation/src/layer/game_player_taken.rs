use xrf_game_contract::MovementInputState;

/// What the loop holds of the player's input by its latest frame.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct GamePlayerTaken {
  /// Latest frame tick.
  pub tick: u64,
  /// Loads the loop put in place by that frame (`LoopFrame::restores`).
  pub(crate) restores: u64,
  /// Actor input state after that tick.
  pub(crate) held: MovementInputState,
  /// Whether the actor's weapon has its trigger held.
  pub(crate) is_trigger_held: bool,
  /// Whether the actor's weapon has its sights raised.
  pub(crate) is_sights_held: bool,
}
