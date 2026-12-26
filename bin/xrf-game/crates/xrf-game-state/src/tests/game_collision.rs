//! Stops the walking player at online props and living creatures, which stand as obstacles in the level physics.

use xrf_game_collision::fixtures::fixture_shells::FixtureShells;
use xrf_game_contract::MovementAction;
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectItem, ObjectVisual};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::fixtures::fixture_falls::creature_shapes;
use crate::fixtures::fixture_states::{LEVEL, player_id, press, record, static_data_mut, walking_state};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::state::game_state::GameState;

/// Ticks of 10 ms the player walks forward for: two seconds, metres past where anything stands.
const WALK_TICKS: u64 = 200;

/// Where every obstacle stands: two metres ahead of the player, along its look.
const AHEAD: Vec3 = Vec3::new(0.0, 0.0, 2.0);

/// Adds an online object `name` of `class` at `position` to `game`, wearing `visual` when given.
fn add(game: &mut GameState, name: &str, class: ClsId, position: Vec3, visual: Option<&str>) -> ObjectId {
  let id: ObjectId = game
    .world
    .objects
    .create(record(String::from(name), class, position, 900), Some(LEVEL))
    .expect("the object created");

  if let Some(visual) = visual.and_then(ObjectVisual::of_name) {
    game.world.objects.set_visual(id, visual);
  }

  game.world.objects.bring_online(id, 0);

  id
}

/// Walks the player of the game `create` makes forward for [`WALK_TICKS`] and returns where its feet end up.
fn walk(create: impl Fn() -> GameState) -> Vec3 {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(create);

  stepper.step([press(MovementAction::Forward, true)]);
  stepper.run([], WALK_TICKS);

  stepper
    .get_state()
    .get_player_body()
    .expect("the player's body")
    .get_feet()
}

#[test]
fn walks_on_past_where_nothing_stands() {
  let feet: Vec3 = walk(walking_state);

  assert!(feet.z > AHEAD.z + 1.0, "{feet}");
}

#[test]
fn stops_the_player_at_an_inventory_box_it_cannot_step_onto() {
  let feet: Vec3 = walk(|| {
    let mut game: GameState = walking_state();

    add(&mut game, "box", ClsId::SInvBox, AHEAD, Some(FixtureShells::CRATE));

    game
  });

  assert!(feet.z < AHEAD.z - 0.5, "stopped short of the box's face: {feet}");
  assert!(feet.y < 0.1, "still on the floor: {feet}");
}

#[test]
fn stops_the_player_at_an_item_lying_on_the_floor_and_lets_it_pass_once_the_item_is_carried() {
  let item_ahead = |is_carried: bool| {
    let mut game: GameState = walking_state();
    let item: ObjectId = add(&mut game, "crate", ClsId::SFood, AHEAD, Some(FixtureShells::CRATE));

    game.world.objects.set_item(item, ObjectItem { condition: 1.0 });

    if is_carried {
      game.world.objects.transfer(item, Some(player_id()), 0);
    }

    game
  };

  assert!(
    walk(|| item_ahead(false)).z < AHEAD.z - 0.5,
    "stopped by the item lying there"
  );
  assert!(walk(|| item_ahead(true)).z > AHEAD.z + 1.0, "past where it lay");
}

#[test]
fn stops_the_player_at_a_living_stalker_and_lets_it_pass_a_dead_one() {
  let stalker_at = |health: f32| {
    let mut game: GameState = walking_state();
    let stalker: ObjectId = add(&mut game, "guard", ClsId::AiStlS, AHEAD, None);

    game.world.objects.set_creature(stalker, ObjectCreature { health });
    static_data_mut(&mut game).creature_shapes = creature_shapes();

    game
  };

  assert!(
    walk(|| stalker_at(1.0)).z < AHEAD.z - 0.3,
    "stopped by the living stalker"
  );
  assert!(walk(|| stalker_at(0.0)).z > AHEAD.z + 1.0, "past the dead one");
}

/// A player touching two creatures at once slides off both the same, whichever body the physics made first: the later
/// made of the two comes online first here, and a load stands them the other way round.
#[test]
fn stops_the_player_between_two_living_stalkers_closer_than_it_fits() {
  let (mut stepper, left): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| {
    let mut game: GameState = walking_state();
    let [left, right]: [ObjectId; 2] = [("left", -0.52), ("right", 0.47)].map(|(name, aside)| {
      let id: ObjectId = game
        .world
        .objects
        .create(
          record(String::from(name), ClsId::AiStlS, AHEAD.with_x(aside), 900),
          Some(LEVEL),
        )
        .expect("the stalker created");

      game.world.objects.set_creature(id, ObjectCreature { health: 1.0 });

      id
    });

    static_data_mut(&mut game).creature_shapes = creature_shapes();
    game.world.objects.bring_online(right, 0);

    (game, left)
  });

  stepper.step([press(MovementAction::Forward, true)]);
  stepper.edit(|state, tick| {
    state.world.objects.bring_online(left, tick);
  });
  stepper.run([], WALK_TICKS);

  let feet: Vec3 = stepper
    .get_state()
    .get_player_body()
    .expect("the player's body")
    .get_feet();

  assert!(feet.z < AHEAD.z, "stopped between them: {feet}");
}
