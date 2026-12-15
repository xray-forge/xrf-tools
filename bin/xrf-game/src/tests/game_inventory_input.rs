use xrf_game_inventory::{InventoryCommand, ItemPlace};
use xrf_game_objects::ObjectId;
use xrf_game_state::{GameControl, GameInventoryModel, GameItemModel};

use crate::input::game_binding_press::GameBindingPress;
use crate::input::game_inventory_ask::GameInventoryAsk;
use crate::input::game_inventory_input::GameInventoryInput;
use crate::screen::game_screen::GameScreen;

/// Creates an inventory holding item 5 in slot 3 and item 6 in the ruck, slot `active_slot` in hand.
fn inventory(active_slot: u8) -> GameInventoryModel {
  let item = |index: u32, place: ItemPlace| GameItemModel {
    id: ObjectId::of_index(index),
    section: String::from("wpn_ak74"),
    place: Some(place),
    weight_kg: 3.0,
    uses_left: None,
  };

  GameInventoryModel {
    items: vec![item(5, ItemPlace::Slot(3)), item(6, ItemPlace::Ruck)],
    active_slot,
    ..GameInventoryModel::default()
  }
}

#[test]
fn turns_use_drop_and_quick_use_into_the_player_commands() {
  let held: GameInventoryModel = inventory(3);
  let looked: Option<&GameInventoryModel> = Some(&held);

  assert_eq!(
    GameInventoryInput::read(GameBindingPress::Use, looked),
    Some(GameInventoryAsk::Control(GameControl::Use)),
    "the loop finds what the use meets"
  );
  assert_eq!(
    GameInventoryInput::read(GameBindingPress::Drop, looked),
    Some(GameInventoryAsk::Control(GameControl::Inventory(
      InventoryCommand::Drop {
        item: ObjectId::of_index(5).get_raw(),
      }
    )))
  );
  assert_eq!(
    GameInventoryInput::read(GameBindingPress::Drop, Some(&inventory(0))),
    None,
    "empty hands drop nothing"
  );
  assert_eq!(
    GameInventoryInput::read(GameBindingPress::Drop, None),
    None,
    "nothing is dropped before the inventory's first model"
  );
  assert_eq!(
    GameInventoryInput::read(GameBindingPress::QuickUse(2), looked),
    Some(GameInventoryAsk::Control(GameControl::Inventory(
      InventoryCommand::UseQuick { slot: 2 }
    )))
  );
  assert_eq!(
    GameInventoryInput::read(GameBindingPress::Inventory, looked),
    Some(GameInventoryAsk::Open(GameScreen::Inventory))
  );
  assert_eq!(GameInventoryInput::read(GameBindingPress::Noclip, looked), None);
}
