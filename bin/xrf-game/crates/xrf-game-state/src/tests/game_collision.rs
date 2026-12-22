//! Stops the walking player at online props and living creatures, which stand as obstacles in the level physics.

use std::time::Duration;

use xrf_game_archive::StateReadNote;
use xrf_game_collision::CreatureShapes;
use xrf_game_collision::fixtures::fixture_shells::FixtureShells;
use xrf_game_config::ConfigFile;
use xrf_game_contract::{MovementAction, MovementInputKind};
use xrf_game_loop::LoopStepper;
use xrf_game_movement::MovementInput;
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectItem, ObjectVisual};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::fixtures::fixture_states::{LEVEL, player_control, player_id, record, static_data_mut, walking_state};
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::game_control::GameControl;
use crate::state::game_saved::GameSaved;
use crate::state::game_state::GameState;

/// Ticks of 10 ms the player walks forward for: two seconds, metres past where anything stands.
const WALK_TICKS: usize = 200;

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

/// Walks the player of `game` forward for [`WALK_TICKS`] and returns where its feet end up.
fn walk(game: GameState) -> Vec3 {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), game);

  stepper
    .step([player_control(GameControl::Input(MovementInput {
      at: Duration::ZERO,
      kind: MovementInputKind::Action {
        action: MovementAction::Forward,
        is_pressed: true,
      },
    }))])
    .expect("a step");

  for _ in 0..WALK_TICKS {
    stepper.step([]).expect("a step");
  }

  stepper
    .get_state()
    .get_player_mover()
    .expect("the player's mover")
    .get_feet()
}

#[test]
fn walks_on_past_where_nothing_stands() {
  let feet: Vec3 = walk(walking_state());

  assert!(feet.z > AHEAD.z + 1.0, "{feet}");
}

#[test]
fn stops_the_player_at_an_inventory_box_it_cannot_step_onto() {
  let mut game: GameState = walking_state();

  add(&mut game, "box", ClsId::SInvBox, AHEAD, Some(FixtureShells::CRATE));

  let feet: Vec3 = walk(game);

  assert!(feet.z < AHEAD.z - 0.5, "stopped short of the box's face: {feet}");
  assert!(feet.y < 0.1, "still on the floor: {feet}");
}

#[test]
fn stops_the_player_at_an_item_lying_on_the_floor_and_lets_it_pass_once_the_item_is_carried() {
  let mut lying: GameState = walking_state();
  let item: ObjectId = add(&mut lying, "crate", ClsId::SFood, AHEAD, Some(FixtureShells::CRATE));

  lying.world.objects.set_item(item, ObjectItem { condition: 1.0 });

  let mut carried: GameState = walking_state();
  let item: ObjectId = add(&mut carried, "crate", ClsId::SFood, AHEAD, Some(FixtureShells::CRATE));

  carried.world.objects.set_item(item, ObjectItem { condition: 1.0 });
  carried.world.objects.transfer(item, Some(player_id()), 0);

  assert!(walk(lying).z < AHEAD.z - 0.5, "stopped by the item lying there");
  assert!(walk(carried).z > AHEAD.z + 1.0, "past where it lay");
}

/// The body forms of the fixtures' creatures: a stalker's.
fn shapes() -> CreatureShapes {
  CreatureShapes::read(
    &ConfigFile::parse(
      "system.ltx",
      "[stalker]\nph_box0_center = 0.0, 0.9, 0.0\nph_box0_size = 0.35, 0.9, 0.35\n",
    )
    .expect("the configs"),
  )
}

#[test]
fn stops_the_player_at_a_living_stalker_and_lets_it_pass_a_dead_one() {
  let stalker_at = |health: f32| {
    let mut game: GameState = walking_state();
    let stalker: ObjectId = add(&mut game, "guard", ClsId::AiStlS, AHEAD, None);

    game.world.objects.set_creature(stalker, ObjectCreature { health });
    static_data_mut(&mut game).creature_shapes = shapes();

    game
  };

  assert!(walk(stalker_at(1.0)).z < AHEAD.z - 0.3, "stopped by the living stalker");
  assert!(walk(stalker_at(0.0)).z > AHEAD.z + 1.0, "past the dead one");
}

/// Walks the player between two living stalkers standing closer than it fits, the later made of them online first, and
/// returns the state's digest at each tick, saved and loaded back in place after every one when `is_saved`.
fn press_between(is_saved: bool) -> Vec<GameStateDigest> {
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

  static_data_mut(&mut game).creature_shapes = shapes();
  game.world.objects.bring_online(right, 0);

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), game);

  stepper
    .step([player_control(GameControl::Input(MovementInput {
      at: Duration::ZERO,
      kind: MovementInputKind::Action {
        action: MovementAction::Forward,
        is_pressed: true,
      },
    }))])
    .expect("a step");

  let tick: u64 = stepper.get_time().tick;

  stepper
    .restore(tick, |state: &mut GameState| {
      state.world.objects.bring_online(left, tick);

      Ok(())
    })
    .expect("the other stalker online");

  (0..WALK_TICKS)
    .map(|_| {
      stepper.step([]).expect("a step");

      let tick: u64 = stepper.get_time().tick;

      if is_saved {
        stepper
          .restore(tick, |state: &mut GameState| {
            let body: Vec<u8> = state.take_saved().encode(&state.static_data.get_state_keys())?;
            let (saved, notes): (GameSaved, Vec<StateReadNote>) = state.read_saved(&body)?;

            assert!(notes.is_empty(), "{notes:?}");

            state.load_saved(saved)
          })
          .expect("loaded");
      }

      GameStateDigest::of(tick, stepper.get_state())
    })
    .collect()
}

/// A player touching two creatures at once slides off both the same, whichever body the physics made first.
#[test]
fn presses_the_player_between_two_stalkers_the_same_saved_every_tick() {
  let [kept, saved]: [Vec<GameStateDigest>; 2] = [false, true].map(press_between);
  let parted: Option<usize> = kept.iter().zip(&saved).position(|(kept, saved)| kept != saved);

  assert_eq!(parted, None, "the first tick the saved run parts at");
}
