use xrf_game_inventory::InventoryCommand;
use xrf_game_loop::LoopFrame;
use xrf_game_movement::MovementCommand;
use xrf_game_objects::ObjectId;

use crate::input::game_binding_press::GameBindingPress;
use crate::input::game_inventory_ask::GameInventoryAsk;
use crate::input::game_inventory_input::GameInventoryInput;
use crate::screen::game_screen::GameScreen;
use crate::state::game_frame::GameFrame;
use crate::state::game_look_target::GameLookTarget;
use crate::tests::fixture_states::latest_frame;

/// Creates the latest frame looking at `looked_at`.
fn frame(looked_at: Option<GameLookTarget>) -> GameFrame {
  let LoopFrame { state, .. } = latest_frame(1);

  GameFrame { looked_at, ..state }
}

#[test]
fn turns_use_drop_and_quick_use_into_the_player_commands() {
  let player: u64 = ObjectId::of_index(0).get_raw();
  let looked: GameFrame = GameFrame {
    active_item: Some(ObjectId::of_index(5)),
    ..frame(Some(GameLookTarget::Item(ObjectId::of_index(1))))
  };

  assert_eq!(
    GameInventoryInput::read(GameBindingPress::Use, &looked),
    Some(GameInventoryAsk::Command(InventoryCommand::Take {
      owner: player,
      item: ObjectId::of_index(1).get_raw(),
    }))
  );
  assert_eq!(
    GameInventoryInput::read(GameBindingPress::Drop, &looked),
    Some(GameInventoryAsk::Command(InventoryCommand::Drop {
      owner: player,
      item: ObjectId::of_index(5).get_raw(),
    }))
  );
  assert_eq!(
    GameInventoryInput::read(GameBindingPress::Drop, &frame(None)),
    None,
    "empty hands drop nothing"
  );
  assert_eq!(
    GameInventoryInput::read(GameBindingPress::QuickUse(2), &looked),
    Some(GameInventoryAsk::Command(InventoryCommand::UseQuick {
      owner: player,
      slot: 2
    }))
  );
  assert_eq!(
    GameInventoryInput::read(GameBindingPress::Inventory, &looked),
    Some(GameInventoryAsk::Open(GameScreen::Inventory))
  );
  assert_eq!(
    GameInventoryInput::read(GameBindingPress::Movement(MovementCommand::ToggleMode), &looked),
    None
  );
}
