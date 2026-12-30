use std::fmt::Debug;

use xrf_game_command::{CommandDeclaration, CommandValues};
use xrf_game_inventory::InventoryCommand;
use xrf_game_objects::EntityName;

use crate::console::commands::inventory::game_inventory_command::{GameInventoryArguments, GameInventoryCommand};
use crate::console::commands::inventory::game_inventory_drop_active_command::{
  GameInventoryDropActiveArguments, GameInventoryDropActiveCommand,
};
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
use crate::console::commands::inventory::game_inventory_take_all_command::{
  GameInventoryTakeAllArguments, GameInventoryTakeAllCommand,
};
use crate::console::commands::inventory::game_inventory_take_command::{
  GameInventoryTakeArguments, GameInventoryTakeCommand,
};
use crate::console::commands::inventory::game_inventory_use_command::GameInventoryUseCommand;
use crate::console::commands::inventory::game_inventory_wield_command::{
  GameInventoryWieldArguments, GameInventoryWieldCommand,
};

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
      entity: String::from("wpn_ak74"),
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
    read::<GameInventoryDropActiveCommand>("40"),
    Ok(GameInventoryDropActiveArguments { owner: Some(40) })
  );
  assert_eq!(
    read::<GameInventoryTakeCommand>("12"),
    Ok(GameInventoryTakeArguments { item: 12, owner: None })
  );
  for (words, owner) in [("30", None), ("30 40", Some(40))] {
    assert_eq!(
      read::<GameInventoryTakeAllCommand>(words),
      Ok(GameInventoryTakeAllArguments { holder: 30, owner })
    );
  }

  assert_eq!(
    read::<GameInventoryWieldCommand>("primary"),
    Ok(GameInventoryWieldArguments {
      slot: String::from("primary"),
      owner: None,
    })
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
      "inventory give needs its entity: inventory give <entity> [owner]",
    ),
    (
      read::<GameInventoryDropCommand>("pistol").map(drop),
      "item is a whole number, not 'pistol'",
    ),
    (
      read::<GameInventoryWieldCommand>("").map(drop),
      "inventory wield needs its slot: inventory wield <slot|none> [owner]",
    ),
    (
      read::<GameInventoryTakeCommand>("1 2 3").map(drop),
      "'3' is past what inventory take takes",
    ),
    (
      read::<GameInventoryMoveCommand>("12").map(drop),
      "inventory move needs its place: inventory move <item> <slot|pack> [owner]",
    ),
    (
      read::<GameInventoryQuickSlotCommand>("2").map(drop),
      "inventory quick_slot needs its entity: inventory quick_slot <1-4> <entity|none> [owner]",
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
fn reads_a_place_as_a_slot_or_the_pack_and_none_as_empty_hands_and_an_empty_quick_slot() {
  for (place, slot) in [("belt", Some(String::from("belt"))), ("pack", None)] {
    assert_eq!(
      GameInventoryMoveCommand::create_command(GameInventoryMoveArguments {
        item: 12,
        place: String::from(place),
        owner: None,
      }),
      InventoryCommand::Move { item: 12, slot }
    );
  }

  for (word, slots) in [("primary", vec![String::from("primary")]), ("none", Vec::new())] {
    assert_eq!(
      GameInventoryWieldCommand::create_command(GameInventoryWieldArguments {
        slot: String::from(word),
        owner: None,
      }),
      InventoryCommand::Activate { slots }
    );
  }

  let quick = |entity: &str| GameInventoryQuickSlotArguments {
    slot: 2,
    entity: String::from(entity),
    owner: None,
  };

  assert_eq!(
    GameInventoryQuickSlotCommand::create_command(quick("bread")),
    InventoryCommand::SetQuick {
      slot: 2,
      entity: Some(EntityName::new("bread")),
    }
  );
  assert_eq!(
    GameInventoryQuickSlotCommand::create_command(quick("none")),
    InventoryCommand::SetQuick { slot: 2, entity: None }
  );
}
