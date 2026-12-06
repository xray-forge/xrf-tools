use std::collections::HashMap;

use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader};

use crate::inventory::inventory_config::InventoryConfig;
use crate::inventory::inventory_slot::InventorySlot;

impl InventoryConfig {
  /// The section declaring the slots and the carried weight.
  pub const SECTION: &'static str = "inventory";

  /// Key of an owner section's own carried weight.
  pub const OWNER_WEIGHT_KEY: &'static str = "inv_max_weight";

  /// Reads `[inventory]` of `system` as `CInventory`'s constructor does: slots from 1 while both `slot_persistent_N` and
  /// `slot_active_N` exist, and `max_weight`; then every section's own `inv_max_weight`. A missing section is an issue
  /// and keeps Anomaly's slots and weight.
  pub fn read(system: &ConfigFile, issues: &mut ConfigIssues) -> Self {
    let owner_weights: HashMap<String, f32> = system
      .get_section_names()
      .filter_map(|name| {
        let mut section: ConfigReader<'_, '_> = system.read_section(name, issues)?;

        Some((String::from(name), section.read::<f32>(Self::OWNER_WEIGHT_KEY)?))
      })
      .collect();
    let defaults: Self = Self {
      owner_weights,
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
