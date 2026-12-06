use xrf_game_inventory::{InventoryCommand, ItemPlace};

use crate::console::commands::game_inventory_commands::GameInventoryCommands;
use crate::read::inventory::game_inventory_report::GameInventoryReport;
use crate::read::inventory::game_inventory_row::GameInventoryRow;

const PLAYER: Option<u64> = Some(7);

fn read(name: &str, line: &str) -> Result<InventoryCommand, String> {
  GameInventoryCommands::read_command(name, line, PLAYER)
}

#[test]
fn reads_each_command_for_the_player_unless_an_owner_is_named() {
  assert_eq!(
    read(GameInventoryCommands::GIVE, "wpn_ak74"),
    Ok(InventoryCommand::Give {
      owner: 7,
      section: String::from("wpn_ak74"),
    })
  );
  assert_eq!(
    read(GameInventoryCommands::DROP, "12 40"),
    Ok(InventoryCommand::Drop { owner: 40, item: 12 })
  );
  assert_eq!(
    read(GameInventoryCommands::TAKE, "12"),
    Ok(InventoryCommand::Take { owner: 7, item: 12 })
  );
  assert_eq!(
    read(GameInventoryCommands::ACTIVATE, "0"),
    Ok(InventoryCommand::Activate { owner: 7, slot: 0 })
  );
  assert_eq!(
    read(GameInventoryCommands::MOVE, "12 7"),
    Ok(InventoryCommand::Move {
      owner: 7,
      item: 12,
      place: ItemPlace::Slot(7),
    })
  );
  assert_eq!(
    read(GameInventoryCommands::MOVE, "12 belt 40"),
    Ok(InventoryCommand::Move {
      owner: 40,
      item: 12,
      place: ItemPlace::Belt,
    })
  );
}

#[test]
fn refuses_missing_extra_and_mistyped_words_and_a_missing_player() {
  assert!(read(GameInventoryCommands::GIVE, "").is_err());
  assert!(read(GameInventoryCommands::DROP, "pistol").is_err());
  assert!(read(GameInventoryCommands::ACTIVATE, "300").is_err());
  assert!(read(GameInventoryCommands::TAKE, "1 2 3").is_err());
  assert!(read(GameInventoryCommands::MOVE, "12").is_err());
  assert!(read(GameInventoryCommands::MOVE, "12 0").is_err());
  assert!(read(GameInventoryCommands::MOVE, "12 pocket").is_err());
  assert!(GameInventoryCommands::read_command(GameInventoryCommands::GIVE, "wpn_ak74", None).is_err());
}

#[test]
fn describes_the_owner_its_weights_and_each_item() {
  let report: GameInventoryReport = GameInventoryReport {
    owner: Some((7, String::from("actor"))),
    rows: vec![GameInventoryRow {
      id: 12,
      section: String::from("wpn_ak74"),
      place: ItemPlace::Slot(3),
      weight_kg: 3.2,
    }],
    active_slot: 3,
    weight_kg: 3.2,
    max_weight_kg: 35.0,
    max_walk_kg: Some(100.0),
  };
  let lines: Vec<String> = report.describe().expect("an owner");

  assert_eq!(
    lines[0],
    "actor (7) carries 3.2 of 35.0 kg, stops walking past 100.0 kg, slot 3 in hand"
  );
  assert_eq!(lines[1], "    12  wpn_ak74  slot 3     3.20 kg");
  assert!(GameInventoryReport::default().describe().is_err());
}
