use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};
use xrf_random::{RandomAddress, RandomStream};

use crate::inventory::inventory_error::InventoryError;
use crate::supply::supply_item::SupplyItem;
use crate::supply::supply_list::SupplyList;
use crate::supply::supply_loadout::SupplyLoadout;
use crate::supply::supply_refusal::SupplyRefusal;
use crate::supply::supply_report::SupplyReport;
use crate::supply::supply_roll::SupplyRoll;
use crate::tests::fixtures::{AMMO, PDA, RIFLE, SECOND_AMMO, TestInventory, inventory, stalker};

fn list(text: &str) -> SupplyList {
  let file: ConfigFile = ConfigFile::parse("custom_data", text).expect("supplies");
  let mut issues: ConfigIssues = ConfigIssues::default();
  let list: SupplyList = SupplyList::read(&file, &mut issues);

  assert!(issues.is_empty(), "{issues:?}");

  list
}

struct Supplied {
  held: Vec<String>,
  report: SupplyReport,
}

fn supplied(list: &SupplyList, level: &str, seed: u64) -> Vec<String> {
  supply(list, level, seed).held
}

fn supply(list: &SupplyList, level: &str, seed: u64) -> Supplied {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = stalker(&mut registry);
  let mut random: RandomStream = RandomStream::new(
    seed,
    RandomAddress {
      domain: 1,
      entity: 2,
      step: 0,
      ordinal: 0,
    },
  );
  let mut roll: SupplyRoll<'_> = SupplyRoll {
    level,
    random: &mut random,
  };

  let report: SupplyReport = inventory.edit().supply(&mut registry, owner, list, &mut roll);

  let mut held: Vec<String> = registry
    .get_children(owner)
    .iter()
    .filter_map(|child| registry.get_records().get(*child))
    .map(|record| record.entity.to_string())
    .collect();

  held.sort();

  Supplied { held, report }
}

#[test]
fn reports_each_entity_that_makes_no_item_once() {
  let Supplied { held, report } = supply(&list("[spawn]\nmedkt = 2\n"), "", 1);

  assert!(held.is_empty());
  assert_eq!(
    report,
    SupplyReport {
      made: 0,
      refusals: vec![SupplyRefusal {
        entity: EntityName::new("medkt"),
        error: InventoryError::NoItem,
      }],
    }
  );
}

#[test]
fn reads_loadouts_spawn_lines_and_the_character_switch() {
  let read: SupplyList = list(
    "[spawn_loadout]\nwpn_ak_5.45 = 2, ammo_type=1\nwpn_pm = level=shore hilltop\n\
     [spawn_loadout2]\ndevice_torch\n\
     [spawn_loadout4]\nnever = 1\n\
     [spawn]\nammo_5.45x39_fmj = 3, prob=0.5\nmedkit = prob=0\n\
     [dont_spawn_character_supplies]\n",
  );

  assert_eq!(
    read.loadouts.len(),
    2,
    "the numbering stops at the first missing section"
  );
  assert_eq!(
    read.loadouts[0][0],
    SupplyLoadout {
      entity: EntityName::new("wpn_ak_5_45"),
      boxes: 2,
      ammo_type: 1,
      levels: None,
    }
  );
  assert!(read.loadouts[0][1].is_offered_on("shore"));
  assert!(!read.loadouts[0][1].is_offered_on("escape"));
  assert_eq!(
    read.items,
    vec![
      SupplyItem {
        entity: EntityName::new("ammo_5_45x39_fmj"),
        count: 3,
        probability: 0.5,
      },
      SupplyItem {
        entity: EntityName::new("medkit"),
        count: 1,
        probability: 1.0,
      },
    ],
    "a zero chance and a missing count both read as 1"
  );
  assert!(read.is_character_skipped);
}

#[test]
fn gives_a_loadout_weapon_with_its_ammo_type_and_every_sure_spawn_line() {
  let given: SupplyList = list(&format!(
    "[spawn_loadout]\n{RIFLE} = 2, ammo_type=1\n[spawn]\n{PDA} = 1\n{AMMO} = 2, prob=1\nunknown_item = 1\n"
  ));

  assert_eq!(
    supplied(&given, "shore", 7),
    vec![
      String::from(SECOND_AMMO),
      String::from(SECOND_AMMO),
      String::from(AMMO),
      String::from(AMMO),
      String::from(PDA),
      String::from(RIFLE),
    ],
    "an unknown item is left out"
  );
}

#[test]
fn picks_one_loadout_line_among_those_offered_on_the_level_and_keeps_the_pick_per_seed() {
  let given: SupplyList = list(&format!("[spawn_loadout]\n{RIFLE} = level=hilltop\n{PDA} = 1\n"));

  assert_eq!(
    supplied(&given, "shore", 7),
    vec![String::from(PDA)],
    "only the PDA is offered on shore"
  );
  assert_eq!(supplied(&given, "hilltop", 3), supplied(&given, "hilltop", 3));
}
