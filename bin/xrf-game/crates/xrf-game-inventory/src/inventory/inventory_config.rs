use std::sync::Arc;

use serde::Serialize;

use crate::creature::creature_inventories::CreatureInventories;
use crate::inventory::inventory_slot::InventorySlot;
use crate::loadout::loadouts::Loadouts;
use crate::slot::slot_definitions::SlotDefinitions;

/// Inventory settings: the slots every inventory has, from `[inventory]` of `system.ltx` (`CInventory::CInventory`),
/// the inventory of each creature, and the loadouts.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct InventoryConfig {
  /// Slots, starting with slot 1. Slot 0 is no slot (`NO_ACTIVE_SLOT`).
  pub slots: Vec<InventorySlot>,
  /// Slots that the game's definitions declare.
  pub declared_slots: Arc<SlotDefinitions>,
  /// Inventory of each creature that has one, by entity. No other creature keeps items.
  pub creatures: Arc<CreatureInventories>,
  pub loadouts: Arc<Loadouts>,
}

impl InventoryConfig {
  /// Slot of the knife, `KNIFE_SLOT`.
  pub const KNIFE_SLOT: u8 = 1;
  /// Slot of the pistol, `INV_SLOT_2`.
  pub const PISTOL_SLOT: u8 = 2;
  /// Slot of the rifle, `INV_SLOT_3`.
  pub const RIFLE_SLOT: u8 = 3;
  pub const GRENADE_SLOT: u8 = 4;
  pub const BINOCULAR_SLOT: u8 = 5;
  pub const BOLT_SLOT: u8 = 6;
  pub const OUTFIT_SLOT: u8 = 7;
  pub const PDA_SLOT: u8 = 8;
  pub const DETECTOR_SLOT: u8 = 9;
  pub const TORCH_SLOT: u8 = 10;
  pub const ARTEFACT_SLOT: u8 = 11;
  pub const HELMET_SLOT: u8 = 12;
  pub const BACKPACK_SLOT: u8 = 13;

  /// Returns slot number `slot`, or `None` for slot 0 or one past the last.
  pub fn get_slot(&self, slot: u8) -> Option<&InventorySlot> {
    self.slots.get(usize::from(slot.checked_sub(1)?))
  }

  /// Returns the number of slots, which is also the number of the last one.
  pub fn count_slots(&self) -> u8 {
    u8::try_from(self.slots.len()).unwrap_or(u8::MAX)
  }
}

impl Default for InventoryConfig {
  /// Creates fourteen slots, for no creatures.
  ///
  /// The slots of the bolt and the scripted animation are persistent. Those of the outfit, detector, torch, helmet and
  /// backpack are never in hand.
  fn default() -> Self {
    let slots: Vec<InventorySlot> = (1..=14_u8)
      .map(|slot| InventorySlot {
        is_persistent: matches!(slot, Self::BOLT_SLOT | 14),
        is_active: !matches!(
          slot,
          Self::OUTFIT_SLOT | Self::DETECTOR_SLOT | Self::TORCH_SLOT | Self::HELMET_SLOT | Self::BACKPACK_SLOT
        ),
      })
      .collect();

    Self {
      slots,
      declared_slots: Arc::default(),
      creatures: Arc::default(),
      loadouts: Arc::default(),
    }
  }
}
