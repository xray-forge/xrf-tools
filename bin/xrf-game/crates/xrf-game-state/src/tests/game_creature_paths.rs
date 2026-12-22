//! Saves and loads a game whose creatures wait for their ways to be searched or make way for others, and plays both on
//! alike.

use xrf_game_archive::StateReadNote;
use xrf_game_loop::LoopStepper;
use xrf_game_navigation::{MoveStatus, PatrolCommand, PatrolRouteType};
use xrf_game_objects::{ObjectId, ObjectPlace, TeleportCause};
use xrf_math::glam::Vec3;

use crate::fixtures::fixture_states::{PATROL, STALKERS, STEP, navigation_grid_over, patrol_state};
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::game_command::GameCommand;
use crate::state::game_saved::GameSaved;
use crate::state::game_state::GameState;
use crate::state::game_world_command::GameWorldCommand;

/// Lists every stalker of the state.
fn list_stalkers() -> impl Iterator<Item = ObjectId> {
  (0..u32::from(STALKERS)).map(ObjectId::of_index)
}

/// Creates the patrol state with every stalker online behind a wall that parts them from the patrol but for one end.
fn crowd_state() -> GameState {
  let mut state: GameState = patrol_state();

  state.level.navigation_grid = Some(navigation_grid_over(|column, row| {
    (row != 15 || column == 0).then_some(0)
  }));

  for id in list_stalkers() {
    let index: u32 = id.get_raw() as u32;
    let place: ObjectPlace = state.world.objects.get_place(id).expect("a place");

    state.world.objects.bring_online(id, 0);
    state.world.objects.teleport_to(
      id,
      ObjectPlace {
        position: Vec3::new((index % 10) as f32 - 4.0, 0.0, 45.0 + (index / 10) as f32),
        level_vertex: None,
        ..place
      },
      TeleportCause::Pose,
    );
  }

  state
}

/// Counts the stalkers waiting for a leg of their way.
fn count_waiting(stepper: &LoopStepper<GameState>) -> usize {
  stepper
    .get_state()
    .world
    .stores
    .navigation
    .paths
    .iter()
    .filter(|(_, path)| path.leg_request.is_some())
    .count()
}

/// Steps `stepper` for two seconds, digesting where it got.
fn play_on(stepper: &mut LoopStepper<GameState>) -> GameStateDigest {
  for _ in 0..200 {
    stepper.step([]).expect("a step");
  }

  GameStateDigest::of(stepper.get_time().tick, stepper.get_state())
}

/// Returns the tick `stepper` is at and its state saved.
fn save(stepper: &LoopStepper<GameState>) -> (u64, Vec<u8>) {
  let state: &GameState = stepper.get_state();
  let body: Vec<u8> = state
    .take_saved()
    .encode(&state.static_data.get_state_keys())
    .expect("a save");

  (stepper.get_time().tick, body)
}

/// Puts `stepper` back to `tick` with the state saved in `body`.
fn load(stepper: &mut LoopStepper<GameState>, tick: u64, body: &[u8]) {
  stepper
    .restore(tick, |state: &mut GameState| {
      let (saved, notes): (GameSaved, Vec<StateReadNote>) = state.read_saved(body)?;

      assert!(notes.is_empty(), "{notes:?}");

      state.load_saved(saved)
    })
    .expect("loaded");
}

#[test]
fn plays_a_save_with_searches_waiting_on_as_the_game_saved() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, crowd_state());

  stepper
    .step(list_stalkers().map(|id| {
      GameCommand::World(GameWorldCommand::Patrol(PatrolCommand::Follow {
        object: id.get_raw(),
        patrol: String::from(PATROL),
        route_type: PatrolRouteType::Continue,
      }))
    }))
    .expect("a step");

  // A tick searches a set number of nodes, so some have their way and others wait for it.
  let waiting: usize = count_waiting(&stepper);

  assert!(waiting > 10 && waiting < usize::from(STALKERS) - 5, "{waiting} waiting");

  let (tick, body): (u64, Vec<u8>) = save(&stepper);
  let played: GameStateDigest = play_on(&mut stepper);

  assert_eq!(count_waiting(&stepper), 0);
  assert!(
    stepper
      .get_state()
      .world
      .stores
      .navigation
      .paths
      .iter()
      .all(|(_, path)| path.status != MoveStatus::Failed)
  );

  load(&mut stepper, tick, &body);
  assert_eq!(count_waiting(&stepper), waiting);
  assert_eq!(play_on(&mut stepper), played);
}

#[test]
fn plays_a_save_with_creatures_making_way_on_as_the_game_saved() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, crowd_state());
  let followers = list_stalkers().filter(|id| id.get_raw() / 10 % 2 == 1);

  stepper
    .step(followers.map(|id| {
      GameCommand::World(GameWorldCommand::Patrol(PatrolCommand::Follow {
        object: id.get_raw(),
        patrol: String::from(PATROL),
        route_type: PatrolRouteType::Continue,
      }))
    }))
    .expect("a step");

  // Every other row stands where it was put, in the way of those that walk.
  let count_giving = |stepper: &LoopStepper<GameState>| stepper.get_state().world.stores.navigation.give_ways.len();

  for _ in 0..1_000 {
    if count_giving(&stepper) > 0 {
      break;
    }

    stepper.step([]).expect("a step");
  }

  let giving: usize = count_giving(&stepper);

  assert!(giving > 0, "somebody was asked aside");

  let (tick, body): (u64, Vec<u8>) = save(&stepper);
  let played: GameStateDigest = play_on(&mut stepper);

  load(&mut stepper, tick, &body);
  assert_eq!(count_giving(&stepper), giving);
  assert_eq!(play_on(&mut stepper), played);
}
