use std::sync::Arc;

use xrf_game_inventory::{
  InventoryCommand, InventoryConfig, InventoryMut, InventoryRefusal, ItemConfig, ItemConfigs, ItemPlace,
};
use xrf_game_loop::{LoopModelRead, LoopOutcome, LoopState};
use xrf_game_objects::{ObjectId, ObjectRecord};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::fixtures::fixture_states::{SPAWN_LEVEL, player_control, player_id, record, state, static_data_mut};
use crate::model::inventory::game_inventory_model_read::GameInventoryModelRead;
use crate::state::game_command::GameCommand;
use crate::state::game_control::GameControl;
use crate::state::game_error::GameError;
use crate::state::game_state::GameState;

/// A rifle for slot 3, which the actor takes in hand.
const RIFLE: &str = "wpn_test";

/// Creates the test game whose inventory knows `RIFLE`, with one rifle lying at `position` and the player online, so
/// what it takes is placed.
fn game_with_rifle_at(position: Vec3) -> (GameState, ObjectId) {
  let mut game: GameState = state();

  game.world.objects.bring_online(player_id(), 0);
  let rifle: ItemConfig = ItemConfig {
    slot: Some(InventoryConfig::RIFLE_SLOT),
    is_ruck_default: false,
    ..ItemConfig::default()
  };
  let items: ItemConfigs = ItemConfigs::new([(String::from(RIFLE), ClsId::WpAk74, rifle)]);

  static_data_mut(&mut game).items = Arc::new(items);

  let lying: ObjectRecord = ObjectRecord {
    section: String::from(RIFLE),
    ..record(
      String::from("rifle"),
      ClsId::WpAk74,
      position,
      ObjectRecord::NO_SPAWN_ID,
    )
  };
  let item: ObjectId = game
    .world
    .objects
    .create(lying, Some(SPAWN_LEVEL))
    .expect("an id for the rifle");

  (game, item)
}

fn command(command: InventoryCommand) -> GameCommand {
  player_control(GameControl::Inventory(command))
}

#[test]
fn the_player_takes_only_within_reach_of_its_eye() {
  // The fixture's flying camera sits at the origin looking along +Z.
  let (mut far, item) = game_with_rifle_at(Vec3::new(0.0, 0.0, 2.5));
  let take: InventoryCommand = InventoryCommand::Take { item: item.get_raw() };

  assert!(matches!(
    far.apply(command(take)),
    LoopOutcome::Refused(GameError::Inventory(InventoryRefusal::OutOfReach))
  ));

  let (mut near, item) = game_with_rifle_at(Vec3::new(0.0, 0.0, 1.5));
  let take: InventoryCommand = InventoryCommand::Take { item: item.get_raw() };

  assert_eq!(near.apply(command(take)), LoopOutcome::Taken);
  assert_eq!(
    near.get_inventory().get_place(item),
    Some(ItemPlace::Slot(InventoryConfig::RIFLE_SLOT))
  );
  assert_eq!(
    GameInventoryModelRead { owner: player_id() }
      .build(&near)
      .find_active_item(),
    Some(item),
    "the actor's take puts the rifle in hand"
  );
}

#[test]
fn a_dropped_item_lands_half_a_metre_ahead_of_the_player() {
  let (mut game, item) = game_with_rifle_at(Vec3::new(0.0, 0.0, 1.0));
  let standing: Vec3 = game
    .world
    .objects
    .get_records()
    .get(player_id())
    .expect("the actor")
    .position;

  assert_eq!(
    game.apply(command(InventoryCommand::Take { item: item.get_raw() })),
    LoopOutcome::Taken
  );
  assert_eq!(
    game.apply(command(InventoryCommand::Drop { item: item.get_raw() })),
    LoopOutcome::Taken
  );

  // No AI map here, so the item lies where the view points, flattened: along +Z from the actor's feet.
  let lying: Vec3 = game.world.objects.get_records().get(item).expect("the rifle").position;

  assert!(lying.distance(standing + Vec3::Z * InventoryMut::DROP_AHEAD) < 1e-5);
  assert_eq!(game.world.objects.get_parent(item), None);
  assert_eq!(game.get_inventory().get_place(item), None);
  assert_eq!(
    GameInventoryModelRead { owner: player_id() }
      .build(&game)
      .find_active_item(),
    None
  );
}
