//! Lines of the `inventory` read.

use xrf_game_objects::{EntityName, ObjectId};
use xrf_game_state::{GameInventoryModel, GameItemModel, GameQuickModel};

use crate::read::inventory::game_inventory_report::GameInventoryReport;

#[test]
fn describes_the_owner_its_weights_each_item_with_its_uses_and_the_quick_slots() {
  let report: GameInventoryReport = GameInventoryReport {
    owner: Some((7, String::from("actor"))),
    inventory: GameInventoryModel {
      items: vec![
        GameItemModel {
          id: ObjectId::of_raw(12).expect("an id"),
          entity: EntityName::new("wpn_ak74"),
          place: Some(String::from("primary")),
          weight_kg: 3.2,
          uses_left: None,
          is_kept: false,
        },
        GameItemModel {
          id: ObjectId::of_raw(13).expect("an id"),
          entity: EntityName::new("bread"),
          place: Some(String::from("pack")),
          weight_kg: 0.3,
          uses_left: Some(2),
          is_kept: false,
        },
      ],
      active_slot: Some(String::from("primary")),
      quick: vec![GameQuickModel {
        slot: 1,
        entity: EntityName::new("bread"),
        count: 1,
      }],
      weight_kg: 3.2,
      max_weight_kg: 35.0,
    },
    max_walk_kg: Some(100.0),
  };
  let lines: Vec<String> = report.describe().expect("an owner");

  assert_eq!(
    lines[0],
    "actor (7) carries 3.2 of 35.0 kg, stops walking past 100.0 kg, primary in hand"
  );
  assert_eq!(lines[1], "    12  wpn_ak74  primary    3.20 kg");
  assert_eq!(lines[2], "    13  bread     pack       0.30 kg  2 uses left");
  assert_eq!(lines[3], "Quick slot 1: bread x1");
  assert!(GameInventoryReport::default().describe().is_err());

  let mut made: GameInventoryReport = report;

  made.inventory.items[1].id = ObjectId::new(13, 1).expect("an id");

  let lines: Vec<String> = made.describe().expect("an owner");

  assert_eq!(
    lines[1], "        12  wpn_ak74  primary    3.20 kg",
    "the column widens to an id with a generation"
  );
  assert_eq!(lines[2], "4294967309  bread     pack       0.30 kg  2 uses left");
}
