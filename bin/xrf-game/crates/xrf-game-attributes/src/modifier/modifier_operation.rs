use xrf_game_objects::Archived;

/// How a modifier changes an attribute's current value, Unreal's `EGameplayModOp`: every addition to the base first,
/// then every factor.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Archived)]
pub enum ModifierOperation {
  /// Adds its magnitude to the base.
  #[archived(tag = 0)]
  Add,
  /// Multiplies the sum by its magnitude.
  #[archived(tag = 1)]
  Multiply,
}
