/// What a creature's body may do in a step, as Unreal's `FMovementProperties` says what a pawn can do: move at all,
/// run, sprint and jump. Movement obeys it and never asks why; the composition makes it from what limits the body. The
/// default permits all four, as a mover with no stamina row is never tired.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MovementCapabilities {
  /// Whether any move key moves it.
  pub can_walk: bool,
  pub can_run: bool,
  pub can_sprint: bool,
  pub can_jump: bool,
}

impl Default for MovementCapabilities {
  /// Every move permitted.
  fn default() -> Self {
    Self {
      can_walk: true,
      can_run: true,
      can_sprint: true,
      can_jump: true,
    }
  }
}
