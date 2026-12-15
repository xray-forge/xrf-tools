use std::fmt::Debug;

use xrf_game_command::{CommandDeclaration, CommandValues};
use xrf_game_inventory::{InventoryCommand, ItemPlace};
use xrf_game_objects::ObjectId;
use xrf_game_state::{GameInventoryModel, GameItemModel, GameQuickModel};

use crate::console::commands::inventory::game_inventory_command::{GameInventoryArguments, GameInventoryCommand};
use crate::console::commands::inventory::game_inventory_drop_command::{
  GameInventoryDropArguments, GameInventoryDropCommand,
};
use crate::console::commands::inventory::game_inventory_give_command::{
  GameInventoryGiveArguments, GameInventoryGiveCommand,
};
use crate::console::commands::inventory::game_inventory_move_command::{
  GameInventoryMoveArguments, GameInventoryMoveCommand,
};
use crate::console::commands::inventory::game_inventory_put_command::{
  GameInventoryPutArguments, GameInventoryPutCommand,
};
use crate::console::commands::inventory::game_inventory_quick_slot_command::{
  GameInventoryQuickSlotArguments, GameInventoryQuickSlotCommand,
};
use crate::console::commands::inventory::game_inventory_quick_use_command::{
  GameInventoryQuickUseArguments, GameInventoryQuickUseCommand,
};
use crate::console::commands::inventory::game_inventory_take_command::{
  GameInventoryTakeArguments, GameInventoryTakeCommand,
};
use crate::console::commands::inventory::game_inventory_use_command::GameInventoryUseCommand;
use crate::console::commands::inventory::game_inventory_wield_command::{
  GameInventoryWieldArguments, GameInventoryWieldCommand,
};
use crate::read::inventory::game_inventory_report::GameInventoryReport;

/// The arguments `C` reads from `words`, the words after its name, or its refusal's words.
fn read<C: CommandDeclaration>(words: &str) -> Result<C::Arguments, String>
where
  C::Arguments: Debug,
{
  CommandValues::read_words(&C::signature(), words)
    .and_then(|values| C::read_arguments(&values))
    .map_err(|refusal| refusal.to_string())
}

#[test]
fn reads_each_verbs_words_the_owner_left_for_the_player_unless_named() {
  assert_eq!(
    read::<GameInventoryCommand>(""),
    Ok(GameInventoryArguments { owner: None })
  );
  assert_eq!(
    read::<GameInventoryGiveCommand>("wpn_ak74"),
    Ok(GameInventoryGiveArguments {
      section: String::from("wpn_ak74"),
      owner: None,
    })
  );
  assert_eq!(
    read::<GameInventoryDropCommand>("12 40"),
    Ok(GameInventoryDropArguments {
      item: 12,
      owner: Some(40),
    })
  );
  assert_eq!(
    read::<GameInventoryTakeCommand>("12"),
    Ok(GameInventoryTakeArguments { item: 12, owner: None })
  );
  assert_eq!(
    read::<GameInventoryWieldCommand>("0"),
    Ok(GameInventoryWieldArguments { slot: 0, owner: None })
  );
  assert_eq!(
    read::<GameInventoryMoveCommand>("12 belt 40"),
    Ok(GameInventoryMoveArguments {
      item: 12,
      place: String::from("belt"),
      owner: Some(40),
    })
  );
  assert_eq!(
    read::<GameInventoryQuickUseCommand>("4"),
    Ok(GameInventoryQuickUseArguments { slot: 4, owner: None })
  );
  assert_eq!(
    read::<GameInventoryPutCommand>("30 12 40"),
    Ok(GameInventoryPutArguments {
      holder: 30,
      item: 12,
      owner: Some(40),
    })
  );
}

#[test]
fn refuses_missing_extra_and_mistyped_words_and_a_quick_slot_past_four() {
  for (refused, refusal) in [
    (
      read::<GameInventoryGiveCommand>("").map(drop),
      "inventory give needs its section: inventory give <section> [owner]",
    ),
    (
      read::<GameInventoryDropCommand>("pistol").map(drop),
      "item is a whole number, not 'pistol'",
    ),
    (
      read::<GameInventoryWieldCommand>("300").map(drop),
      "slot is 300, past its bounds 0 to 255",
    ),
    (
      read::<GameInventoryTakeCommand>("1 2 3").map(drop),
      "'3' is past what inventory take takes",
    ),
    (
      read::<GameInventoryMoveCommand>("12").map(drop),
      "inventory move needs its place: inventory move <item> <slot|belt|ruck> [owner]",
    ),
    (
      read::<GameInventoryQuickSlotCommand>("2").map(drop),
      "inventory quick_slot needs its section: inventory quick_slot <1-4> <section|none> [owner]",
    ),
    (
      read::<GameInventoryQuickSlotCommand>("5 bread").map(drop),
      "slot is 5, past its bounds 1 to 4",
    ),
    (
      read::<GameInventoryQuickUseCommand>("2 bread").map(drop),
      "owner is a whole number, not 'bread'",
    ),
    (
      read::<GameInventoryPutCommand>("box 12").map(drop),
      "holder is a whole number, not 'box'",
    ),
    (
      read::<GameInventoryUseCommand>("").map(drop),
      "inventory use needs its item: inventory use <item> [owner]",
    ),
  ] {
    assert_eq!(refused, Err(String::from(refusal)));
  }
}

#[test]
fn reads_a_move_place_and_a_quick_slot_emptied_by_none() {
  assert_eq!(GameInventoryMoveCommand::read_place("7"), Ok(ItemPlace::Slot(7)));
  assert_eq!(GameInventoryMoveCommand::read_place("belt"), Ok(ItemPlace::Belt));
  assert_eq!(GameInventoryMoveCommand::read_place("ruck"), Ok(ItemPlace::Ruck));

  for word in ["0", "pocket"] {
    assert_eq!(
      GameInventoryMoveCommand::read_place(word),
      Err(format!("'{word}' is no place: give a slot number from 1, belt or ruck"))
    );
  }

  let quick = |section: &str| GameInventoryQuickSlotArguments {
    slot: 2,
    section: String::from(section),
    owner: None,
  };

  assert_eq!(
    GameInventoryQuickSlotCommand::create_command(quick("bread")),
    InventoryCommand::SetQuick {
      slot: 2,
      section: Some(String::from("bread")),
    }
  );
  assert_eq!(
    GameInventoryQuickSlotCommand::create_command(quick("none")),
    InventoryCommand::SetQuick { slot: 2, section: None }
  );
}

#[test]
fn describes_the_owner_its_weights_each_item_with_its_uses_and_the_quick_slots() {
  let report: GameInventoryReport = GameInventoryReport {
    owner: Some((7, String::from("actor"))),
    inventory: GameInventoryModel {
      items: vec![
        GameItemModel {
          id: ObjectId::of_raw(12).expect("an id"),
          section: String::from("wpn_ak74"),
          place: Some(ItemPlace::Slot(3)),
          weight_kg: 3.2,
          uses_left: None,
        },
        GameItemModel {
          id: ObjectId::of_raw(13).expect("an id"),
          section: String::from("bread"),
          place: Some(ItemPlace::Ruck),
          weight_kg: 0.3,
          uses_left: Some(2),
        },
      ],
      active_slot: 3,
      quick: vec![GameQuickModel {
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
