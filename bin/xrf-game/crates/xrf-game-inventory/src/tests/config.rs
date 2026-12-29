use std::sync::Arc;

use xrf_game_config::{ConfigFile, ConfigIssues};

use crate::inventory::inventory_config::InventoryConfig;
use crate::inventory::inventory_slot::InventorySlot;

const SYSTEM: &str = "\
[inventory]
slot_persistent_1 = false
slot_active_1 = true
slot_persistent_2 = true
slot_active_2 = false
slot_persistent_4 = false
slot_active_4 = true
max_weight = 40

[stalker]
inv_max_weight = 1000
";

#[test]
fn slots_run_until_a_number_is_missing() {
  let system: ConfigFile = ConfigFile::parse("system.ltx", SYSTEM).expect("parsed");
  let mut issues: ConfigIssues = ConfigIssues::default();
  let inventory: InventoryConfig = InventoryConfig::read(&system, &Arc::default(), &mut issues);

  assert!(issues.is_empty(), "{:?}", issues.iter().collect::<Vec<_>>());
  assert_eq!(
    inventory.slots,
    [
      InventorySlot {
        is_persistent: false,
        is_active: true
      },
      InventorySlot {
        is_persistent: true,
        is_active: false
      },
    ]
  );
  assert_eq!(inventory.max_weight, 40.0);
  assert_eq!(inventory.get_owner_weight("stalker"), 1000.0);
  assert_eq!(inventory.get_owner_weight("actor"), 40.0);
}
