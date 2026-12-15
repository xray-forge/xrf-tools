use std::convert::Infallible;

use xrf_game_inventory::{InventoryCommand, ItemPlace};
use xrf_game_objects::ObjectId;
use xrf_game_state::{
  GameCommand, GameControl, GameControlCommand, GameInventoryFrame, GameItemFrame, GameQuickFrame, GameWorldCommand,
};

use crate::console::commands::game_inventory_commands::GameInventoryCommands;
use crate::read::inventory::game_inventory_report::GameInventoryReport;

const PLAYER: Option<u64> = Some(7);

/// Reads command `name`'s `line` for [`PLAYER`], its level, which no inventory command carries, left out to compare.
fn read(name: &str, line: &str) -> Result<GameCommand<()>, String> {
  GameInventoryCommands::read_command(name, line, PLAYER).map(|command| {
    let Ok(read) = command.try_map_level(|_| Ok::<(), Infallible>(()));

    read
  })
}

/// Returns the command telling `owner` its inventory `command`.
fn control(owner: u64, command: InventoryCommand) -> GameCommand<()> {
  GameCommand::Control(GameControlCommand {
    creature: owner,
    control: GameControl::Inventory(command),
  })
}

#[test]
fn reads_each_command_for_the_player_unless_an_owner_is_named() {
  assert_eq!(
    read(GameInventoryCommands::GIVE, "wpn_ak74"),
    Ok(GameCommand::World(GameWorldCommand::Give {
      owner: 7,
      section: String::from("wpn_ak74"),
    }))
  );
  assert_eq!(
    read(GameInventoryCommands::DROP, "12 40"),
    Ok(control(40, InventoryCommand::Drop { item: 12 }))
  );
  assert_eq!(
    read(GameInventoryCommands::TAKE, "12"),
    Ok(control(7, InventoryCommand::Take { item: 12 }))
  );
  assert_eq!(
    read(GameInventoryCommands::ACTIVATE, "0"),
    Ok(control(7, InventoryCommand::Activate { slot: 0 }))
  );
  assert_eq!(
    read(GameInventoryCommands::MOVE, "12 7"),
    Ok(control(
      7,
      InventoryCommand::Move {
        item: 12,
        place: ItemPlace::Slot(7),
      }
    ))
  );
  assert_eq!(
    read(GameInventoryCommands::MOVE, "12 belt 40"),
    Ok(control(
      40,
      InventoryCommand::Move {
        item: 12,
        place: ItemPlace::Belt,
      }
    ))
  );
  assert_eq!(
    read(GameInventoryCommands::QUICK, "2 bread"),
    Ok(control(
      7,
      InventoryCommand::SetQuick {
        slot: 2,
        section: Some(String::from("bread")),
      }
    ))
  );
  assert_eq!(
    read(GameInventoryCommands::QUICK, "2 none 40"),
    Ok(control(40, InventoryCommand::SetQuick { slot: 2, section: None }))
  );
  assert_eq!(
    read(GameInventoryCommands::QUICK_USE, "4"),
    Ok(control(7, InventoryCommand::UseQuick { slot: 4 }))
  );
  assert_eq!(
    read(GameInventoryCommands::PUT, "30 12 40"),
    Ok(control(40, InventoryCommand::Put { holder: 30, item: 12 }))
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
  assert!(read(GameInventoryCommands::QUICK, "2").is_err());
  assert!(read(GameInventoryCommands::QUICK, "first bread").is_err());
  assert!(read(GameInventoryCommands::QUICK_USE, "2 bread").is_err());
  assert!(read(GameInventoryCommands::PUT, "30").is_err());
  assert!(read(GameInventoryCommands::PUT, "box 12").is_err());
  assert!(GameInventoryCommands::read_command(GameInventoryCommands::GIVE, "wpn_ak74", None).is_err());
}

#[test]
fn describes_the_owner_its_weights_each_item_with_its_uses_and_the_quick_slots() {
  let report: GameInventoryReport = GameInventoryReport {
    owner: Some((7, String::from("actor"))),
    inventory: GameInventoryFrame {
      items: vec![
        GameItemFrame {
          id: ObjectId::of_raw(12).expect("an id"),
          section: String::from("wpn_ak74"),
          place: Some(ItemPlace::Slot(3)),
          weight_kg: 3.2,
          uses_left: None,
        },
        GameItemFrame {
          id: ObjectId::of_raw(13).expect("an id"),
          section: String::from("bread"),
          place: Some(ItemPlace::Ruck),
          weight_kg: 0.3,
          uses_left: Some(2),
        },
      ],
      active_slot: 3,
      quick: vec![GameQuickFrame {
        slot: 1,
        section: String::from("bread"),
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
    "actor (7) carries 3.2 of 35.0 kg, stops walking past 100.0 kg, slot 3 in hand"
  );
  assert_eq!(lines[1], "    12  wpn_ak74  slot 3     3.20 kg");
  assert_eq!(lines[2], "    13  bread     ruck       0.30 kg  2 uses left");
  assert_eq!(lines[3], "Quick slot 1: bread x1");
  assert!(GameInventoryReport::default().describe().is_err());

  let mut made: GameInventoryReport = report;

  made.inventory.items[1].id = ObjectId::new(13, 1).expect("an id");

  let lines: Vec<String> = made.describe().expect("an owner");

  assert_eq!(
    lines[1], "        12  wpn_ak74  slot 3     3.20 kg",
    "the column widens to an id with a generation"
  );
  assert_eq!(lines[2], "4294967309  bread     ruck       0.30 kg  2 uses left");
}
