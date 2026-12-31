use std::sync::Arc;

use xrf_game_attributes::AttributeRegistry;
use xrf_game_contract::ItemType;
use xrf_game_inventory::{
  InventoryCommand, InventoryMut, InventoryRefusal, ItemDefinition, ItemDefinitions, ItemGear, ItemPlace,
};
use xrf_game_loop::{LoopOutcome, LoopState};
use xrf_game_movement::MovementCamera;
use xrf_game_objects::{EntityName, ObjectId, ObjectItem, ObjectRecord, ObjectRegistry};
use xrf_game_vitals::WornPowerLoss;
use xrf_math::glam::Vec3;

use crate::fixtures::fixture_states::{
  PRIMARY_SLOT, SPAWN_LEVEL, create_item, edit_inventory, geometry_of, ground_mesh, player_control, player_id, record,
  state, static_data_mut, world_command, world_of,
};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::state::game_command::GameCommand;
use crate::state::game_control::GameControl;
use crate::state::game_error::GameError;
use crate::state::game_state::GameState;
use crate::state::game_world_command::GameWorldCommand;

/// For the slot that the actor takes in hand.
const RIFLE: &str = "wpn_test";

/// The player is online, so items it takes are placed.
fn game_with_rifle_at(position: Vec3) -> (GameState, ObjectId) {
  let mut game: GameState = state();

  game.world.objects.bring_online(player_id(), 0);
  let rifle: ItemDefinition = create_item(ItemType::Firearm, PRIMARY_SLOT);
  let items: ItemDefinitions = ItemDefinitions::new([(EntityName::new(RIFLE), rifle)], &AttributeRegistry::default());

  static_data_mut(&mut game).items = Arc::new(items);

  let lying: ObjectRecord = ObjectRecord {
    entity: EntityName::new(RIFLE),
    ..record(String::from("rifle"), "wpn_ak74", position)
  };
  let item: ObjectId = game
    .world
    .objects
    .create(lying, Some(*SPAWN_LEVEL))
    .expect("an id for the rifle");

  game.world.objects.set_item(item, ObjectItem { condition: 1.0 });

  (game, item)
}

fn command(command: InventoryCommand) -> GameCommand {
  player_control(GameControl::Inventory(command))
}

#[test]
fn the_player_takes_only_within_reach_of_its_eye() {
  // The flying camera is at the origin, looking along +Z.
  let (mut far, item) = game_with_rifle_at(Vec3::new(0.0, 0.0, 2.5));
  let take: InventoryCommand = InventoryCommand::Take { item: item.get_raw() };

  assert!(matches!(
    far.apply(command(take)),
    LoopOutcome::Refused(GameError::Inventory(InventoryRefusal::OutOfReach))
  ));

  let (mut near, item) = game_with_rifle_at(Vec3::new(0.0, 0.0, 1.5));
  let take: InventoryCommand = InventoryCommand::Take { item: item.get_raw() };

  assert_eq!(near.apply(command(take)), LoopOutcome::Taken);
  assert_eq!(near.get_inventory().get_place_name(item), Some(PRIMARY_SLOT));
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

  game.apply_deferred();

  // Without level faces the item lies along the flattened view from the actor's feet.
  let lying: Vec3 = game.world.objects.get_records().get(item).expect("the rifle").position;

  assert!(lying.distance(standing + Vec3::Z * InventoryMut::DROP_AHEAD) < 1e-5);
  assert_eq!(game.world.objects.get_parent(item), None);
  assert_eq!(game.get_inventory().get_place(item), None);
  assert_eq!(
    game.get_inventory().get_active_item(&game.world.objects, player_id()),
    None
  );
}

/// The ground is [`ground_mesh`]. A roof the mesh does not cover is 10 m up from z 27 to 33, with a wall at z 30.
/// Returns the rifle's place.
fn drop_from(eye: Vec3) -> Vec3 {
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

    game.level.navigation_mesh = Some(ground_mesh(0.0));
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
    world_command(GameWorldCommand::Pose(MovementCamera::looking_at(eye, eye + Vec3::Z))),
    command(InventoryCommand::Drop { item: item.get_raw() }),
  ] {
    stepper.step([command]);
  }

  stepper
    .get_state()
    .world
    .objects
    .get_records()
    .get(item)
    .expect("the rifle")
    .position
}

#[test]
fn a_dropped_item_lies_on_the_first_solid_face_under_it_whatever_the_mesh_covers() {
  let on_roof: Vec3 = drop_from(Vec3::new(0.0, 11.0, 28.0));
  let past_edge: Vec3 = drop_from(Vec3::new(0.0, 11.0, 32.8));
  let on_ground: Vec3 = drop_from(Vec3::new(0.0, 1.0, 32.8));

  assert!(on_roof.distance(Vec3::new(0.0, 10.0, 28.5)) < 1e-3, "{on_roof}");
  assert!(past_edge.distance(Vec3::new(0.0, 0.0, 33.3)) < 1e-3, "{past_edge}");
  assert!(on_ground.distance(past_edge) < 1e-3, "{on_ground}");
}

#[test]
fn an_item_dropped_against_a_wall_falls_on_the_near_side_of_it() {
  let lying: Vec3 = drop_from(Vec3::new(0.0, 11.0, 29.7));

  assert!(lying.distance(Vec3::new(0.0, 10.0, 29.7)) < 1e-3, "{lying}");
}

#[test]
fn worn_gear_tires_its_wearer_and_carried_gear_does_not() {
  const OUTFIT: &str = "stalker_outfit";

  let mut game: GameState = state();
  let outfit: ItemDefinition = ItemDefinition {
    gear: ItemGear {
      power_loss: Some(0.9),
      ..ItemGear::default()
    },
    ..create_item(ItemType::Outfit, "outfit")
  };

  static_data_mut(&mut game).items = Arc::new(ItemDefinitions::new(
    [(EntityName::new(OUTFIT), outfit)],
    &AttributeRegistry::default(),
  ));
  game.world.objects.bring_online(player_id(), 0);

  let (mut inventory, objects): (InventoryMut<'_>, &mut ObjectRegistry) = edit_inventory(&mut game);
  let worn: ObjectId = inventory
    .give(objects, player_id(), &EntityName::new(OUTFIT))
    .expect("given and put on");

  assert_eq!(game.get_load(player_id()).worn, WornPowerLoss::of([0.9]));

  let (mut inventory, objects): (InventoryMut<'_>, &mut ObjectRegistry) = edit_inventory(&mut game);

  inventory
    .move_to(objects, player_id(), worn, ItemPlace::Pack)
    .expect("taken off");
  assert_eq!(game.get_load(player_id()).worn, WornPowerLoss::default());
}

#[test]
fn a_game_keeps_places_and_the_hand_offline_and_empties_a_hand_whose_item_is_released() {
  let (mut game, _): (GameState, ObjectId) = game_with_rifle_at(Vec3::ZERO);

  game.apply_deferred();

  let give = |game: &mut GameState| {
    let (mut inventory, objects): (InventoryMut<'_>, &mut ObjectRegistry) = edit_inventory(game);

    inventory
      .give(objects, player_id(), &EntityName::new(RIFLE))
      .expect("given")
  };
  let (first, second): (ObjectId, ObjectId) = (give(&mut game), give(&mut game));
  let (mut inventory, objects): (InventoryMut<'_>, &mut ObjectRegistry) = edit_inventory(&mut game);
  let primary: ItemPlace = inventory.get().get_place(first).expect("placed");

  for (item, place) in [(first, ItemPlace::Pack), (second, primary)] {
    inventory.move_to(objects, player_id(), item, place).expect("moved");
  }

  game.world.objects.take_offline(player_id());
  game.apply_deferred();
  game.world.objects.bring_online(player_id(), 1);
  game.apply_deferred();

  assert_eq!(game.get_inventory().get_place(first), Some(ItemPlace::Pack));
  assert_eq!(
    game.get_inventory().get_active_item(&game.world.objects, player_id()),
    Some(second)
  );

  game.release(second);
  assert_eq!(game.get_inventory().get_active_slot(player_id()), None);
}
