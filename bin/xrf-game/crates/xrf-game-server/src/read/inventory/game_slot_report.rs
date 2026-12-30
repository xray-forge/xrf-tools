use xrf_game_inventory::SlotDefinition;

/// Slot of an owner, as `inventory slots` shows it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameSlotReport {
  pub(crate) name: String,
  /// Places that the owner has in it now, with what it wears.
  pub(crate) places: u32,
  /// Places that the owner has in it whatever it wears.
  pub(crate) own_places: u32,
  pub(crate) definition: SlotDefinition,
}
