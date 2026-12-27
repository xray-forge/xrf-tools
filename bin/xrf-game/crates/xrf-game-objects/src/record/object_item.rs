use xrf_game_serialization::StateSerialize;

/// Inventory item row (`CSE_ALifeInventoryItem`).
#[derive(Clone, Copy, Debug, PartialEq, StateSerialize)]
pub struct ObjectItem {
  /// Wear from 0 (broken) to 1 (new), `m_fCondition`.
  pub condition: f32,
}

impl ObjectItem {
  /// Condition of a new item, as the constructor of `CSE_ALifeInventoryItem` sets it.
  pub const NEW_CONDITION: f32 = 1.0;
}
