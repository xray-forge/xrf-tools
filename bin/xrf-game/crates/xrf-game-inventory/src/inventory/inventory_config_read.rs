use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader};
use xrf_game_contract::CreatureTypes;

use crate::inventory::inventory_config::InventoryConfig;
use crate::inventory::inventory_slot::InventorySlot;

impl InventoryConfig {
  /// Section with the slots and the carry weight.
  pub const SECTION: &'static str = "inventory";

  /// Key of an owner section's own carry weight.
  pub const OWNER_WEIGHT_KEY: &'static str = "inv_max_weight";

  /// Reads `[inventory]` of `system` as X-Ray's `CInventory` constructor does, then `inv_max_weight` of every section.
  /// Creatures of `creature_types` own the inventories.
  ///
  /// Slots are read from 1 while both `slot_persistent_N` and `slot_active_N` exist. A missing section adds an issue
  /// and keeps the default slots and weight.
  pub fn read(system: &ConfigFile, creature_types: &Arc<CreatureTypes>, issues: &mut ConfigIssues) -> Self {
    let owner_weights: HashMap<String, f32> = system
      .get_section_names()
      .filter_map(|name| {
        let mut section: ConfigReader<'_, '_> = system.read_section(name, issues)?;

        Some((String::from(name), section.read::<f32>(Self::OWNER_WEIGHT_KEY)?))
      })
      .collect();
    let defaults: Self = Self {
      owner_weights,
      creature_types: Arc::clone(creature_types),
      ..Self::default()
    };
    let Some(mut section): Option<ConfigReader<'_, '_>> = system.require_section(Self::SECTION, issues) else {
      return defaults;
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

    let config: Self = Self {
      slots,
      max_weight: section.require_or("max_weight", defaults.max_weight),
      owner_weights: defaults.owner_weights,
      creature_types: defaults.creature_types,
    };

    log::info!(
      "Inventory as [{}]: {} slots, {} kg carried",
      section.get_name(),
      config.slots.len(),
      config.max_weight
    );

    config
  }
}
