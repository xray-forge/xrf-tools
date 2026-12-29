use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader};

use crate::inventory::inventory_config::InventoryConfig;
use crate::inventory::inventory_slot::InventorySlot;

impl InventoryConfig {
  /// Section with the slots.
  pub const SECTION: &'static str = "inventory";

  /// Reads the slots of `[inventory]` of `system` as X-Ray's `CInventory` constructor does, for no creatures and with
  /// no loadouts.
  ///
  /// Slots are read from 1 while both `slot_persistent_N` and `slot_active_N` exist. A missing section adds an issue
  /// and keeps the default slots.
  pub fn read(system: &ConfigFile, issues: &mut ConfigIssues) -> Self {
    let Some(mut section): Option<ConfigReader<'_, '_>> = system.require_section(Self::SECTION, issues) else {
      return Self::default();
    };
    let mut slots: Vec<InventorySlot> = Vec::new();

    for slot in 1..=u8::MAX {
      let (persistent, active) = (format!("slot_persistent_{slot}"), format!("slot_active_{slot}"));

      if !section.has(&persistent) || !section.has(&active) {
        break;
      }

      slots.push(InventorySlot {
        is_persistent: section.require_or(&persistent, false),
        is_active: section.require_or(&active, true),
      });
    }

    log::info!("Inventory as [{}]: {} slots", section.get_name(), slots.len());

    Self {
      slots,
      ..Self::default()
    }
  }
}
