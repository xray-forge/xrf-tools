//! Lines of the `inventory` read.

use xrf_game_objects::{EntityName, ObjectId};
use xrf_game_state::{GameInventoryModel, GameItemModel, GameQuickModel};

use crate::read::inventory::game_inventory_report::GameInventoryReport;

#[test]
fn describes_the_owner_its_weights_each_item_with_its_uses_and_the_quick_slots() {
  let report: GameInventoryReport = GameInventoryReport {
    owner: Some((7, String::from("actor"))),
    is_item: false,
    inventory: GameInventoryModel {
      items: vec![
        GameItemModel {
          id: ObjectId::of_raw(12).expect("an id"),
          entity: EntityName::new("wpn_ak74"),
          place: Some(String::from("primary")),
          weight_kg: 3.2,
          contents: None,
          uses_left: None,
          is_kept: false,
        },
        GameItemModel {
          id: ObjectId::of_raw(13).expect("an id"),
          entity: EntityName::new("bread"),
          place: Some(String::from("pack")),
          weight_kg: 0.3,
          contents: None,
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
    money: 2500,
    max_walk_kg: Some(100.0),
  };
  let lines: Vec<String> = report.describe().expect("an owner");

  assert_eq!(
    lines[0],
    "actor (7) carries 3.2 of 35.0 kg, stops walking past 100.0 kg, primary in hand, 2500 money"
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

#[test]
fn describes_what_is_in_a_bag_and_in_an_item_with_slots_alone() {
  let describe = |max_weight_kg: f32| -> Vec<String> {
    GameInventoryReport {
      owner: Some((9, String::from("bag"))),
      is_item: true,
      inventory: GameInventoryModel {
        items: vec![GameItemModel {
          id: ObjectId::of_raw(12).expect("an id"),
          entity: EntityName::new("pouch"),
          place: None,
          weight_kg: 0.5,
          contents: Some(2),
          uses_left: None,
          is_kept: false,
        }],
        weight_kg: 0.5,
        max_weight_kg,
        ..GameInventoryModel::default()
      },
      money: 0,
      max_walk_kg: None,
    }
    .describe()
    .expect("a holder")
  };

  assert_eq!(
    describe(10.0),
    [
      "bag (9) has 0.5 of 10.0 kg loose in it",
      "    12  pouch      0.50 kg  holds 2"
    ]
  );
  assert_eq!(describe(0.0)[0], "bag (9) holds only what its slots take");
}
