/// Moves that a creature's body may make in a step, set from its limits such as stamina.
///
/// The default permits all four, so a mover without a stamina row never tires.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MovementCapabilities {
  /// Whether movement keys move the body at all.
  pub can_walk: bool,
  pub can_run: bool,
  pub can_sprint: bool,
  pub can_jump: bool,
}

impl Default for MovementCapabilities {
  /// Returns capabilities with every move permitted.
  fn default() -> Self {
    Self {
      can_walk: true,
      can_run: true,
      can_sprint: true,
      can_jump: true,
    }
  }
}
