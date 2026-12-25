use xrf_collections::BTreeMap;
use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_objects::ObjectVisual;

use crate::inventory::inventory_config::InventoryConfig;
use crate::inventory::inventory_slot::InventorySlot;
use crate::item::item_config::ItemConfig;
use crate::item::item_configs::ItemConfigs;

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

[wpn_ak74]
class = WP_AK74
visual = dynamics\\weapons\\wpn_ak74\\wpn_ak74.ogf
inv_weight = 3.2
cost = 9000
slot = 2
default_to_ruck = false

[ammo_5.45x39_fmj]
class = AMMO_S
inv_weight = 0.33
cost = 300
slot = -1
box_size = 30

[stalker_outfit]
class = E_STLK
inv_weight = 8
cost = 20000
slot = 6
default_to_ruck = false
additional_inventory_weight = 10
additional_inventory_weight2 = 5
artefact_count = 3
helmet_avaliable = false
power_loss = 0.1

[af_medusa]
class = ARTEFACT
inv_weight = 0.5
cost = 4000
slot = -1
belt = true
default_to_ruck = false
additional_inventory_weight = 2

[esc_lamp]
class = O_PHYS_S
";

fn read() -> (InventoryConfig, ItemConfigs, ConfigIssues) {
  let system: ConfigFile = ConfigFile::parse("system.ltx", SYSTEM).expect("parsed");
  let mut issues: ConfigIssues = ConfigIssues::default();
  let inventory: InventoryConfig = InventoryConfig::read(&system, &mut issues);
  let items: ItemConfigs = ItemConfigs::read(&system, &BTreeMap::new());

  (inventory, items, issues)
}

#[test]
fn slots_run_until_a_number_is_missing() {
  let (inventory, _, issues) = read();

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

#[test]
fn items_read_by_their_class() {
  let (_, items, _) = read();

  assert_eq!(items.len(), 4, "the lamp is no item");
  assert_eq!(
    items.get("wpn_ak74"),
    Some(&ItemConfig {
      visual: ObjectVisual::of_name("dynamics\\weapons\\wpn_ak74\\wpn_ak74"),
      weight: 3.2,
      cost: 9000,
      slot: Some(3),
      is_ruck_default: false,
      ..ItemConfig::default()
    })
  );
  assert_eq!(items.get("ammo_5.45x39_fmj").and_then(|it| it.box_size), Some(30));
  assert_eq!(
    items.get("ammo_5.45x39_fmj").and_then(|it| it.visual.clone()),
    None,
    "it names no visual"
  );
  assert_eq!(
    items.get("stalker_outfit").map(|it| (
      it.slot,
      it.belt_width,
      it.is_helmet_allowed,
      it.extra_weight_npc,
      it.power_loss
    )),
    Some((Some(7), 3, false, 5.0, Some(0.1)))
  );
  assert_eq!(
    items
      .get("af_medusa")
      .map(|it| (it.is_belt, it.is_ruck_default, it.extra_weight)),
    Some((true, false, 2.0))
  );
}
