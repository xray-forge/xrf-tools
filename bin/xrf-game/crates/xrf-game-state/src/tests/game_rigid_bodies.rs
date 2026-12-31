//! Dropped items fall, come to rest on the level and on each other, and fall again when what they lie on is taken.

use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::Arc;

use xrf_game_attributes::AttributeRegistry;
use xrf_game_collision::RigidBody;
use xrf_game_collision::fixtures::fixture_shells::FixtureShells;
use xrf_game_contract::ItemType;
use xrf_game_inventory::{InventoryCommand, ItemDefinitions};
use xrf_game_loop::{LoopBlend, LoopState};
use xrf_game_objects::{EntityName, ObjectId, ObjectItem, ObjectPlace, ObjectRecord, ObjectVisual, TeleportCause};
use xrf_math::glam::Vec3;

use crate::fixtures::fixture_states::{
  LEVEL, PRIMARY_SLOT, create_item, player_control, player_id, record, static_data_mut, walking_state,
};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::state::game_command::GameCommand;
use crate::state::game_control::GameControl;
use crate::state::game_pose::GamePose;
use crate::state::game_state::GameState;

const ITEM: &str = "wpn_test";

/// Four seconds, enough for a drop from the hand to come to rest.
const FALL_TICKS: u64 = 400;

/// Seven seconds, well past the five on the ground after which a body rests even while it rocks.
const ROCKING_TICKS: u64 = 700;

/// Metres that bodies at rest may sink into what they lie on.
const SINK: f32 = 0.04;

/// A game on a flat floor whose items look like `visual`, with one at each of `positions`.
fn game_with(visual: &str, positions: &[Vec3]) -> (GameState, Vec<ObjectId>) {
  let mut game: GameState = walking_state();

  static_data_mut(&mut game).items = Arc::new(ItemDefinitions::new(
    [(EntityName::new(ITEM), create_item(ItemType::Firearm, PRIMARY_SLOT))],
    &AttributeRegistry::default(),
  ));
  game.world.objects.bring_online(player_id(), 0);

  let items: Vec<ObjectId> = positions
    .iter()
    .enumerate()
    .map(|(index, position)| {
      let objects = &mut game.world.objects;
      let upright: ObjectRecord = ObjectRecord {
        direction: Vec3::ZERO,
        ..record(format!("item_{index}"), ITEM, *position)
      };
      let id: ObjectId = objects.create(upright, Some(*LEVEL)).expect("the item");

      objects.set_item(id, ObjectItem { condition: 1.0 });
      objects.set_visual(id, ObjectVisual::of_name(visual).expect("a visual"));
      objects.bring_online(id, 0);

      id
    })
    .collect();

  (game, items)
}

fn take(item: ObjectId) -> GameCommand {
  player_control(GameControl::Inventory(InventoryCommand::Take { item: item.get_raw() }))
}

fn drop(item: ObjectId) -> GameCommand {
  player_control(GameControl::Inventory(InventoryCommand::Drop { item: item.get_raw() }))
}

fn get_place(stepper: &SyncTestStepper, id: ObjectId) -> ObjectPlace {
  stepper.get_state().world.objects.get_place(id).expect("a place")
}

fn is_falling(stepper: &SyncTestStepper, id: ObjectId) -> bool {
  stepper.get_state().find_rigid_body(id).is_some()
}

#[test]
fn a_dropped_item_falls_from_the_hand_and_rests_on_the_floor() {
  let (mut stepper, items): (SyncTestStepper, Vec<ObjectId>) =
    SyncTestStepper::new_with(|| game_with(FixtureShells::PLANK, &[Vec3::new(0.0, 0.0, 1.0)]));
  let item: ObjectId = items[0];

  stepper.step([take(item)]);
  stepper.step([drop(item)]);

  let dropped: ObjectPlace = get_place(&stepper, item);

  assert!(dropped.position.y > 1.0, "at the hand: {dropped:?}");
  assert!(is_falling(&stepper, item));

  stepper.run([], 20);

  let flying: ObjectPlace = get_place(&stepper, item);

  assert!(flying.position.y < dropped.position.y, "falling: {flying:?}");
  assert_ne!(flying.direction, dropped.direction, "turning");

  stepper.run([], FALL_TICKS);

  let lying: ObjectPlace = get_place(&stepper, item);

  // On its bottom or on a side: the plank is 0.2 m wide and 0.4 m tall on its origin.
  assert!((-SINK..0.45).contains(&lying.position.y), "on the floor: {lying:?}");
  assert!(!is_falling(&stepper, item), "at rest: {lying:?}");

  stepper.run([], 50);
  assert_eq!(get_place(&stepper, item), lying, "it stays");
}

#[test]
fn two_items_dropped_at_one_spot_come_to_rest_apart() {
  let near: Vec3 = Vec3::new(0.0, 0.0, 1.0);
  let (mut stepper, items): (SyncTestStepper, Vec<ObjectId>) =
    SyncTestStepper::new_with(|| game_with(FixtureShells::CRATE, &[near, near]));

  for item in &items {
    stepper.step([take(*item)]);
  }

  stepper.step(items.iter().map(|item| drop(*item)));
  stepper.run([], FALL_TICKS);

  let [one, other]: [Vec3; 2] = [items[0], items[1]].map(|item| {
    assert!(!is_falling(&stepper, item), "at rest");

    let place: ObjectPlace = get_place(&stepper, item);

    // The crate's centre is half a metre over its origin, whichever way it lies.
    place.position + ObjectPlace::get_rotation(place.direction) * (Vec3::Y * 0.5)
  });

  assert!(
    one.distance(other) > 1.0 - 2.0 * SINK,
    "a crate is a metre across: {one} and {other}"
  );
}

#[test]
fn an_item_dropped_against_a_solid_prop_starts_beside_it() {
  let (mut stepper, items): (SyncTestStepper, Vec<ObjectId>) = SyncTestStepper::new_with(|| {
    let (mut game, items) = game_with(FixtureShells::PLANK, &[Vec3::new(0.0, 0.0, 1.0)]);
    let objects = &mut game.world.objects;
    let prop: ObjectRecord = ObjectRecord {
      direction: Vec3::ZERO,
      ..record(String::from("stash"), "inventory_box", Vec3::new(0.0, 0.6, 0.9))
    };
    let prop: ObjectId = objects.create(prop, Some(*LEVEL)).expect("the prop");

    objects.set_visual(prop, ObjectVisual::of_name(FixtureShells::CRATE).expect("a visual"));
    objects.bring_online(prop, 0);

    (game, items)
  });
  let item: ObjectId = items[0];

  stepper.step([take(item)]);
  stepper.step([drop(item)]);

  let dropped: ObjectPlace = get_place(&stepper, item);

  assert!(dropped.position.z.abs() < 0.05, "over the player's feet: {dropped:?}");

  // Propped on its end, it may rock for seconds before it rests.
  stepper.run([], ROCKING_TICKS);

  let lying: ObjectPlace = get_place(&stepper, item);
  // The plank is 2 m long, 0.4 m tall on its origin and 0.2 m wide. The box may prop it on end.
  let up: Vec3 = ObjectPlace::get_rotation(lying.direction).inverse() * Vec3::Y;
  let lowest: f32 = lying.position.y + up.y * 0.2 - up.abs().dot(Vec3::new(1.0, 0.2, 0.1));

  assert!(
    !is_falling(&stepper, item) && lowest.abs() < SINK,
    "on the floor: {lying:?}"
  );
}

#[test]
fn an_item_falls_when_the_one_it_lies_on_is_taken() {
  let (mut stepper, items): (SyncTestStepper, Vec<ObjectId>) = SyncTestStepper::new_with(|| {
    game_with(
      FixtureShells::CRATE,
      &[
        Vec3::new(0.0, 0.0, 0.9),
        Vec3::new(0.0, 1.0, 0.9),
        Vec3::new(0.0, 2.0, 0.9),
        Vec3::new(1.2, 0.0, 0.9),
      ],
    )
  });
  let [under, middle, top, beside]: [ObjectId; 4] = [items[0], items[1], items[2], items[3]];

  stepper.run([], 10);
  assert!(!items.iter().any(|item| is_falling(&stepper, *item)), "all at rest");

  stepper.step([take(under)]);
  assert!(
    is_falling(&stepper, middle) && is_falling(&stepper, top),
    "the pile falls"
  );
  assert!(!is_falling(&stepper, beside), "one beside it stays");

  stepper.run([], FALL_TICKS);

  let heights: [f32; 2] = [middle, top].map(|item| get_place(&stepper, item).position.y);

  assert!(
    heights[0].abs() < SINK && (heights[1] - 1.0).abs() < 2.0 * SINK,
    "{heights:?}"
  );
  assert!(!is_falling(&stepper, middle) && !is_falling(&stepper, top));
}

#[test]
fn an_item_that_leans_falls_when_its_support_is_taken_though_neither_is_higher() {
  let (mut stepper, items): (SyncTestStepper, Vec<ObjectId>) = SyncTestStepper::new_with(|| {
    let (mut game, items) = game_with(
      FixtureShells::PLANK,
      &[Vec3::new(0.0, 0.0, 0.9), Vec3::new(0.0, 0.0, 0.9)],
    );
    // One end on the floor, as low as the plank it lies across.
    let leaning: ObjectPlace = ObjectPlace {
      position: Vec3::new(0.0, 0.42, 0.9),
      direction: Vec3::new(0.0, FRAC_PI_2, 0.42),
      ..game.world.objects.get_place(items[1]).expect("a place")
    };

    game.world.objects.teleport_to(items[1], leaning, TeleportCause::Drop);

    (game, items)
  });
  let [support, leaning]: [ObjectId; 2] = [items[0], items[1]];

  stepper.step([take(support)]);
  assert!(is_falling(&stepper, leaning));

  stepper.run([], FALL_TICKS);

  let lying: ObjectPlace = get_place(&stepper, leaning);

  assert!(!is_falling(&stepper, leaning) && lying.position.y < 0.25, "{lying:?}");
}

#[test]
fn an_item_made_for_its_holder_wakes_nothing_at_its_feet() {
  let (mut stepper, items): (SyncTestStepper, Vec<ObjectId>) =
    SyncTestStepper::new_with(|| game_with(FixtureShells::CRATE, &[Vec3::ZERO]));

  stepper.edit(|state, _| {
    let objects = &mut state.world.objects;
    let place: ObjectPlace = objects.get_place(player_id()).expect("a place");
    let made: ObjectId = objects.create_in_play(&EntityName::new(ITEM), place).expect("an item");

    objects.set_visual(made, ObjectVisual::of_name(FixtureShells::CRATE).expect("a visual"));
    objects.transfer(made, Some(player_id()), 1);
    state.apply_deferred();
  });

  assert!(!is_falling(&stepper, items[0]));
}

#[test]
fn an_item_without_a_shell_is_laid_on_the_floor_at_once() {
  let (mut stepper, items): (SyncTestStepper, Vec<ObjectId>) =
    SyncTestStepper::new_with(|| game_with("no\\shell", &[Vec3::new(0.0, 0.0, 1.0)]));

  stepper.step([take(items[0])]);
  stepper.step([drop(items[0])]);

  assert!(!is_falling(&stepper, items[0]));
  assert_eq!(get_place(&stepper, items[0]).position.y, 0.0);
}

#[test]
fn an_item_at_rest_moves_when_another_hits_it() {
  let (mut stepper, items): (SyncTestStepper, Vec<ObjectId>) = SyncTestStepper::new_with(|| {
    game_with(
      FixtureShells::CRATE,
      &[
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.5),
        Vec3::new(0.0, 1.0, 1.5),
        Vec3::new(3.0, 0.0, 1.5),
      ],
    )
  });
  let [thrown, hit, over, beside]: [ObjectId; 4] = [items[0], items[1], items[2], items[3]];
  let before: ObjectPlace = get_place(&stepper, hit);

  stepper.run([], 10);
  stepper.edit(|state, _| {
    let body: RigidBody = RigidBody {
      velocity: Vec3::Z * 6.0,
      ..RigidBody::default()
    };

    state.world.stores.rigid_bodies.insert(thrown, body, 10);
  });
  stepper.run([], 30);

  assert!(is_falling(&stepper, hit), "the one hit moves");
  assert!(is_falling(&stepper, over), "and the one on it");
  assert!(!is_falling(&stepper, beside), "one out of the way stays");

  stepper.run([], 2 * FALL_TICKS);

  // Friction, and the crate on it, stop it within a tenth of a metre.
  assert!(
    get_place(&stepper, hit).position.z > before.position.z + 0.05,
    "it was pushed on"
  );
  assert!(
    !items.iter().any(|item| is_falling(&stepper, *item)),
    "all at rest again"
  );
}

#[test]
fn an_item_taken_out_of_the_air_falls_no_more() {
  let (mut stepper, items): (SyncTestStepper, Vec<ObjectId>) =
    SyncTestStepper::new_with(|| game_with(FixtureShells::PLANK, &[Vec3::new(0.0, 0.0, 1.0)]));
  let item: ObjectId = items[0];

  stepper.step([take(item)]);
  stepper.step([drop(item)]);
  stepper.run([], 10);
  assert!(is_falling(&stepper, item));

  stepper.step([take(item)]);
  assert!(!is_falling(&stepper, item));
  assert_eq!(stepper.get_state().world.objects.get_parent(item), Some(player_id()));
}

#[test]
fn an_item_dropped_offline_lies_at_the_feet_of_who_dropped_it() {
  let (mut game, items): (GameState, Vec<ObjectId>) = game_with(FixtureShells::PLANK, &[Vec3::new(0.0, 0.0, 1.0)]);
  let item: ObjectId = items[0];
  let feet: Vec3 = game.world.objects.get_place(player_id()).expect("a place").position;

  game.world.objects.transfer(item, Some(player_id()), 0);
  game.world.objects.take_offline(player_id());
  game.apply_deferred();
  game.world.objects.transfer(item, None, 1);
  game.world.objects.teleport_to(
    item,
    ObjectPlace {
      position: feet + Vec3::Y,
      ..game.world.objects.get_place(player_id()).expect("a place")
    },
    TeleportCause::Drop,
  );
  game.apply_deferred();

  assert!(!game.world.objects.is_online(item));
  assert!(game.find_rigid_body(item).is_none());
  assert_eq!(game.world.objects.get_place(item).expect("a place").position, feet);
}

#[test]
fn an_item_that_falls_out_of_the_level_lies_where_its_owner_stood() {
  let (mut stepper, items): (SyncTestStepper, Vec<ObjectId>) =
    SyncTestStepper::new_with(|| game_with(FixtureShells::PLANK, &[Vec3::new(0.0, 0.0, 1.0)]));
  let item: ObjectId = items[0];

  stepper.step([take(item)]);
  stepper.step([drop(item)]);

  let feet: Vec3 = get_place(&stepper, player_id()).position;

  stepper.edit(|state, _| {
    let place: ObjectPlace = state.world.objects.get_place(item).expect("a place");

    state.world.objects.teleport_to(
      item,
      ObjectPlace {
        position: Vec3::Y * -20.0,
        ..place
      },
      TeleportCause::Drop,
    );
  });
  stepper.step([]);

  assert!(!is_falling(&stepper, item));
  assert_eq!(get_place(&stepper, item).position, feet);
}

#[test]
fn a_falling_item_turns_the_short_way_between_ticks_past_the_vertical() {
  let (stepper, items): (SyncTestStepper, Vec<ObjectId>) =
    SyncTestStepper::new_with(|| game_with(FixtureShells::PLANK, &[Vec3::new(0.0, 0.0, 1.0)]));
  let lying: GamePose = stepper
    .get_state()
    .get_frame()
    .poses
    .iter()
    .find(|pose| pose.id == items[0])
    .expect("the item's pose")
    .clone();
  let turned = |direction: Vec3| GamePose {
    direction,
    is_moving: true,
    ..lying.clone()
  };
  // Pitched past straight up, the same turn is told by another heading and roll half a turn away.
  let before: GamePose = turned(Vec3::new(1.5, 0.0, 0.0));
  let after: GamePose = turned(ObjectPlace::get_angles(ObjectPlace::get_rotation(Vec3::new(
    1.7, 0.0, 0.0,
  ))));
  let between: GamePose = before.blend(&after, 0.5);
  let middle: f32 =
    ObjectPlace::get_rotation(between.direction).angle_between(ObjectPlace::get_rotation(Vec3::new(1.6, 0.0, 0.0)));

  assert!((after.direction.y.abs() - PI).abs() < 1e-3, "{:?}", after.direction);
  assert!(middle < 1e-2, "{middle}");
}
