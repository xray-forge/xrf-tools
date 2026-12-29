use std::sync::Arc;

use serde::Serialize;
use xrf_collections::HashMap;
use xrf_game_contract::CreatureTypes;

use crate::inventory::inventory_slot::InventorySlot;

/// Inventory settings from `[inventory]` of `system.ltx` (`CInventory::CInventory`): the slots, and the carry weight
/// before equipment.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct InventoryConfig {
  /// Slots, starting with slot 1. Slot 0 is no slot (`NO_ACTIVE_SLOT`).
  pub slots: Vec<InventorySlot>,
  /// Carry weight, in kilograms (`max_weight`).
  pub max_weight: f32,
  /// Carry weight, in kilograms, of each owner section that gives one in place of `max_weight` (`inv_max_weight`,
  /// `CInventoryOwner::Load`). Stalkers of some trees have up to 10,000,000.
  pub owner_weights: HashMap<String, f32>,
  /// Type of each creature section, which decides who keeps an inventory.
  #[serde(skip)]
  pub creature_types: Arc<CreatureTypes>,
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

  /// Returns the carry weight of an owner of `section` before equipment, in kilograms.
  pub fn get_owner_weight(&self, section: &str) -> f32 {
    self.owner_weights.get(section).copied().unwrap_or(self.max_weight)
  }

  /// Returns the number of slots, which is also the number of the last one.
  pub fn count_slots(&self) -> u8 {
    u8::try_from(self.slots.len()).unwrap_or(u8::MAX)
  }
}

impl Default for InventoryConfig {
  /// Creates fourteen slots and a carry weight of 35 kg, for no owners.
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
      max_weight: 35.0,
      owner_weights: HashMap::new(),
      creature_types: Arc::default(),
    }
  }
}
