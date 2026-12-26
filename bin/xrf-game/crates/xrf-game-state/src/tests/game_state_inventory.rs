use std::sync::Arc;

use xrf_game_inventory::{
  InventoryCommand, InventoryConfig, InventoryMut, InventoryRefusal, ItemDefinition, ItemDefinitions, ItemPlace,
};
use xrf_game_loop::{LoopOutcome, LoopState};
use xrf_game_movement::MovementCamera;
use xrf_game_objects::{ObjectId, ObjectRecord};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::fixtures::fixture_states::{
  SPAWN_LEVEL, geometry_of, navigation_grid, player_control, player_id, record, state, static_data_mut, world_of,
};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::state::game_command::GameCommand;
use crate::state::game_control::GameControl;
use crate::state::game_error::GameError;
use crate::state::game_state::GameState;
use crate::state::game_world_command::GameWorldCommand;

/// A rifle for slot 3, which the actor takes in hand.
const RIFLE: &str = "wpn_test";

/// Creates the test game whose inventory knows `RIFLE`, with one rifle lying at `position` and the player online, so
/// what it takes is placed.
fn game_with_rifle_at(position: Vec3) -> (GameState, ObjectId) {
  let mut game: GameState = state();

  game.world.objects.bring_online(player_id(), 0);
  let rifle: ItemDefinition = ItemDefinition {
    slot: Some(InventoryConfig::RIFLE_SLOT),
    is_ruck_default: false,
    ..ItemDefinition::new(ClsId::WpAk74)
  };
  let items: ItemDefinitions = ItemDefinitions::new([(String::from(RIFLE), rifle)]);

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
    near.get_inventory().get_active_item(&near.world.objects, player_id()),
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

  // No level faces here, so the item lies where the view points, flattened: along +Z from the actor's feet.
  let lying: Vec3 = game.world.objects.get_records().get(item).expect("the rifle").position;

  assert!(lying.distance(standing + Vec3::Z * InventoryMut::DROP_AHEAD) < 1e-5);
  assert_eq!(game.world.objects.get_parent(item), None);
  assert_eq!(game.get_inventory().get_place(item), None);
  assert_eq!(
    game.get_inventory().get_active_item(&game.world.objects, player_id()),
    None
  );
}

/// Drops a rifle by the player whose eye is at `eye`, looking along +Z, over the ground of [`navigation_grid`] with a
/// roof the map does not cover 10 m up, from z 27 to 33, and a wall across it at z 30. Returns where the rifle lies and
/// the node of the map it lies on.
fn drop_from(eye: Vec3) -> (Vec3, Option<u32>) {
  let flat = |height: f32, near: f32, far: f32| {
    [
      Vec3::new(-5.0, height, near),
      Vec3::new(-5.0, height, far),
      Vec3::new(5.0, height, far),
      Vec3::new(5.0, height, near),
    ]
  };

  let (mut stepper, item): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| {
    let (mut game, item) = game_with_rifle_at(Vec3::new(0.0, 0.0, 1.0));

    game.level.navigation_grid = Some(navigation_grid(0));
    game.level.physics = world_of(&geometry_of(&[
      flat(0.0, 15.0, 65.0),
      flat(10.0, 27.0, 33.0),
      [
        Vec3::new(-5.0, 10.0, 30.0),
        Vec3::new(-5.0, 13.0, 30.0),
        Vec3::new(5.0, 13.0, 30.0),
        Vec3::new(5.0, 10.0, 30.0),
      ],
    ]));

    (game, item)
  });

  for command in [
    command(InventoryCommand::Take { item: item.get_raw() }),
    GameCommand::World(GameWorldCommand::Pose(MovementCamera::looking_at(eye, eye + Vec3::Z))),
    command(InventoryCommand::Drop { item: item.get_raw() }),
  ] {
    stepper.step([command]);
  }

  let lying: &ObjectRecord = stepper
    .get_state()
    .world
    .objects
    .get_records()
    .get(item)
    .expect("the rifle");

  (lying.position, lying.level_vertex)
}

#[test]
fn a_dropped_item_lies_on_the_first_solid_face_under_it_whatever_the_map_covers() {
  let (on_roof, _) = drop_from(Vec3::new(0.0, 11.0, 28.0));
  let (past_edge, under_edge) = drop_from(Vec3::new(0.0, 11.0, 32.8));
  let (on_ground, under) = drop_from(Vec3::new(0.0, 1.0, 32.8));

  assert!(on_roof.distance(Vec3::new(0.0, 10.0, 28.5)) < 1e-3, "{on_roof}");
  assert!(past_edge.distance(Vec3::new(0.0, 0.0, 33.3)) < 1e-3, "{past_edge}");
  assert!(on_ground.distance(past_edge) < 1e-3, "{on_ground}");
  assert!(under.is_some() && under == under_edge, "{under:?}, {under_edge:?}");
}

#[test]
fn an_item_dropped_against_a_wall_falls_on_the_near_side_of_it() {
  let (lying, _) = drop_from(Vec3::new(0.0, 11.0, 29.7));

  assert!(lying.distance(Vec3::new(0.0, 10.0, 29.7)) < 1e-3, "{lying}");
}
