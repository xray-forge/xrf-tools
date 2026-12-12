use xrf_game_objects::{StateDigest, StateHasher};

/// How a modifier changes an attribute's current value, Unreal's `EGameplayModOp`: every addition to the base first,
/// then every factor.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ModifierOperation {
  /// Adds its magnitude to the base.
  Add,
  /// Multiplies the sum by its magnitude.
  Multiply,
}

impl StateDigest for ModifierOperation {
  fn digest(&self, hasher: &mut StateHasher) {
    let index: u8 = match self {
      Self::Add => 0,
      Self::Multiply => 1,
    };

    index.digest(hasher);
  }
}
