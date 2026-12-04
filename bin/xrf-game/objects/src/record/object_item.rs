use crate::digest::state_digest::StateDigest;
use crate::digest::state_hasher::StateHasher;

/// Inventory item row: what every item keeps of its own (`CSE_ALifeInventoryItem`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObjectItem {
  /// Wear from 0 (broken) to 1 (new), `m_fCondition`.
  pub condition: f32,
}

impl ObjectItem {
  /// A new item's condition, as `CSE_ALifeInventoryItem`'s constructor sets it.
  pub const NEW_CONDITION: f32 = 1.0;
}

impl StateDigest for ObjectItem {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { condition } = self;

    condition.digest(hasher);
  }
}
