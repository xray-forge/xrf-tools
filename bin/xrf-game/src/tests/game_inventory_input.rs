use xrf_game_inventory::InventoryCommand;
use xrf_game_loop::LoopFrame;
use xrf_game_movement::MovementCommand;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::input::game_binding_press::GameBindingPress;
use crate::input::game_inventory_ask::GameInventoryAsk;
use crate::input::game_inventory_input::GameInventoryInput;
use crate::input::game_look_target::GameLookTarget;
use crate::screen::game_screen::GameScreen;
use crate::state::game_frame::GameFrame;
use crate::state::game_pose::GamePose;
use crate::tests::fixtures::latest_frame;

/// Creates a takeable free-standing item pose `index` at `position`.
fn item(index: u32, position: Vec3) -> GamePose {
  GamePose {
    id: ObjectId::of_index(index),
    position,
    direction: Vec3::ZERO,
    holder: None,
    teleports: 0,
    is_takeable: true,
    motion: None,
    visual: None,
    kind: None,
  }
}

/// Creates the latest frame with the eye at the origin looking along +Z over `poses`.
fn frame(poses: Vec<GamePose>) -> GameFrame {
  let LoopFrame { state, .. } = latest_frame(1);

  GameFrame { poses, ..state }
}

fn taken(frame: &GameFrame) -> Option<u32> {
  match GameInventoryInput::find_looked_at(frame)? {
    GameLookTarget::Item(item) => Some(item.get_index()),
    GameLookTarget::Holder(_) => None,
  }
}

#[test]
fn picks_the_item_nearest_the_view_ray_within_reach() {
  // Item 1 lies off the ray, item 2 on it, item 3 on it but past reach, item 4 behind the eye.
  let looked: GameFrame = frame(vec![
    item(1, Vec3::new(0.6, 0.0, 1.0)),
    item(2, Vec3::new(0.1, 0.0, 1.8)),
    item(3, Vec3::new(0.0, 0.0, 2.5)),
    item(4, Vec3::new(0.0, 0.0, -0.5)),
  ]);

  assert_eq!(taken(&looked), Some(2));
}

#[test]
fn skips_held_untakeable_and_far_off_ray_items() {
  let held: GamePose = GamePose {
    holder: Some(ObjectId::of_index(9)),
    ..item(1, Vec3::new(0.0, 0.0, 1.0))
  };
  let fixed: GamePose = GamePose {
    is_takeable: false,
    motion: None,
    visual: None,
    kind: None,
    ..item(2, Vec3::new(0.0, 0.0, 1.0))
  };
  let aside: GamePose = item(3, Vec3::new(1.2, 0.0, 1.0));

  assert_eq!(taken(&frame(vec![held, fixed, aside])), None);
}

#[test]
fn turns_use_drop_and_quick_use_into_the_player_commands() {
  let player: u64 = ObjectId::of_index(0).get_raw();
  let looked: GameFrame = GameFrame {
    active_item: Some(ObjectId::of_index(5)),
    ..frame(vec![item(1, Vec3::new(0.0, 0.0, 1.0))])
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
    GameInventoryInput::read(GameBindingPress::Drop, &frame(Vec::new())),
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
