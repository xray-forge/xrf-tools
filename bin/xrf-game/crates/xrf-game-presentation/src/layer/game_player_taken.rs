use xrf_game_contract::MovementInputState;

/// Player's input as the loop holds it in its latest frame.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct GamePlayerTaken {
  /// Tick of the frame.
  pub tick: u64,
  /// Number of restores by that frame (`LoopFrame::restores`).
  pub(crate) restores: u64,
  /// State of the actor's movement keys after that tick.
  pub(crate) held: MovementInputState,
  /// Whether the trigger of the actor's weapon is held.
  pub(crate) is_trigger_held: bool,
  /// Whether the sights of the actor's weapon are raised.
  pub(crate) is_sights_held: bool,
}
