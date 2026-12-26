use serde::Serialize;
use xrf_collections::HashMap;

use crate::inventory::inventory_slot::InventorySlot;

/// The inventory's settings from `system.ltx`'s `[inventory]` (`CInventory::CInventory`): its slots, numbered from 1,
/// and the weight an owner carries before additions, which an owner's own section may replace.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct InventoryConfig {
  /// Slot 1 first; slot 0 is no slot, `NO_ACTIVE_SLOT`.
  pub slots: Vec<InventorySlot>,
  /// Kilograms (`max_weight`).
  pub max_weight: f32,
  /// Kilograms each owner section carries in place of `max_weight` (`inv_max_weight`, `CInventoryOwner::Load`), up
  /// to 10,000,000 for some trees' stalkers.
  pub owner_weights: HashMap<String, f32>,
}

impl InventoryConfig {
  /// The knife's slot, `KNIFE_SLOT`.
  pub const KNIFE_SLOT: u8 = 1;
  /// The pistol's slot, `INV_SLOT_2`.
  pub const PISTOL_SLOT: u8 = 2;
  /// The rifle's slot, `INV_SLOT_3`.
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

  /// The slot of number `slot`; `None` for slot 0 or one past the last.
  pub fn get_slot(&self, slot: u8) -> Option<&InventorySlot> {
    self.slots.get(usize::from(slot.checked_sub(1)?))
  }

  /// The kilograms an owner of `section` carries before additions.
  pub fn get_owner_weight(&self, section: &str) -> f32 {
    self.owner_weights.get(section).copied().unwrap_or(self.max_weight)
  }

  /// How many slots there are, the last one's number.
  pub fn count_slots(&self) -> u8 {
    u8::try_from(self.slots.len()).unwrap_or(u8::MAX)
  }
}

impl Default for InventoryConfig {
  /// An `[inventory]` of fourteen slots, the bolt's and the scripted animation's persistent, the outfit's,
  /// detector's, torch's, helmet's and backpack's never in hand; 35 kg.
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
    }
  }
}
