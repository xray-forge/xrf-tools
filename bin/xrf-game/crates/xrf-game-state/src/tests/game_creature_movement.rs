//! Holds what moves a creature through the tick's whole step: the strongest of its patrol, its formation and the hit it
//! takes moves it, what it attacks turns it apart from its way, all of it goes on over a save, and a death ends it.

use xrf_game_archive::StateReadNote;
use xrf_game_behaviour::{CreatureMemory, HitReaction, Sense, Stimulus};
use xrf_game_contract::{CreatureIntent, MovementAction};
use xrf_game_loop::LoopStepper;
use xrf_game_movement::{MovementCamera, MovementMode, Mover};
use xrf_game_navigation::{NavigationGrid, PathFollower};
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectPlace};
use xrf_math::glam::Vec3;

use crate::fixtures::fixture_falls::fall_state;
use crate::fixtures::fixture_states::{STEP, follow_patrol, patrol_state, player_id, press, walker_id};
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::game_attack_command::GameAttackCommand;
use crate::state::game_command::GameCommand;
use crate::state::game_saved::GameSaved;
use crate::state::game_state::GameState;
use crate::state::game_world_command::GameWorldCommand;

/// Ticks a creature reacts to a hit for.
const REACTION_TICKS: usize = (HitReaction::DURATION.as_millis() / STEP.as_millis()) as usize;

/// Creates the patrol state's walker on its patrol, half a second along it.
fn walking() -> LoopStepper<GameState> {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, patrol_state());

  stepper
    .step([GameCommand::World(GameWorldCommand::Patrol(follow_patrol()))])
    .expect("a step");
  run(&mut stepper, 50);

  stepper
}

/// Steps `stepper` `ticks` times with nothing sent.
fn run(stepper: &mut LoopStepper<GameState>, ticks: usize) {
  for _ in 0..ticks {
    stepper.step([]).expect("a step");
  }
}

/// Changes `stepper`'s state in place between ticks, as nothing in play does.
fn change(stepper: &mut LoopStepper<GameState>, change: impl FnOnce(&mut GameState, u64)) {
  let tick: u64 = stepper.get_time().tick;

  stepper
    .restore(tick, |state: &mut GameState| {
      change(state, tick);

      Ok(())
    })
    .expect("changed");
}

/// Has the walker remember a hit of the last tick by someone who stood at `striker`.
fn strike(stepper: &mut LoopStepper<GameState>, striker: Vec3) {
  change(stepper, |state, tick| {
    state.world.stores.memories.insert(
      walker_id(),
      CreatureMemory {
        stimuli: vec![Stimulus {
          subject: player_id(),
          sense: Sense::Hit,
          tick: tick - 1,
          position: striker,
          strength: 0.1,
        }],
      },
      tick,
    );
  });
}

/// Stalker the walker is told to attack, standing at the field's start.
fn target_id() -> ObjectId {
  ObjectId::of_index(0)
}

/// Tells the walker to attack `target`, or to stop with none.
fn attack(target: Option<ObjectId>) -> GameCommand {
  GameCommand::World(GameWorldCommand::Attack(GameAttackCommand {
    attacker: walker_id().get_raw(),
    target: target.map(ObjectId::get_raw),
  }))
}

fn place(stepper: &LoopStepper<GameState>) -> ObjectPlace {
  stepper
    .get_state()
    .world
    .objects
    .get_place(walker_id())
    .expect("the walker's place")
}

fn intent(stepper: &LoopStepper<GameState>) -> Option<CreatureIntent> {
  stepper.get_state().world.stores.intents.get(walker_id()).cloned()
}

fn velocity(stepper: &LoopStepper<GameState>) -> Vec3 {
  stepper
    .get_state()
    .world
    .stores
    .movers
    .get(walker_id())
    .expect("the walker's mover")
    .get_velocity()
}

fn path(stepper: &LoopStepper<GameState>) -> Option<PathFollower> {
  stepper
    .get_state()
    .world
    .stores
    .navigation
    .paths
    .get(walker_id())
    .cloned()
}

#[test]
fn a_hit_stands_a_walker_turned_to_its_striker_and_the_patrol_goes_on_after() {
  let mut stepper: LoopStepper<GameState> = walking();
  let walked: Option<PathFollower> = path(&stepper);

  assert!(velocity(&stepper).length() > 1.0, "walking");

  let struck: Vec3 = place(&stepper).position;
  // Behind it along `-x`: a facing no way of the patrol has.
  let striker: Vec3 = struck - Vec3::X * 10.0;

  strike(&mut stepper, striker);
  run(&mut stepper, REACTION_TICKS);

  assert_eq!(place(&stepper).position, struck, "stood where it was struck");
  assert_eq!(velocity(&stepper), Vec3::ZERO);
  assert_eq!(
    path(&stepper),
    walked.clone().map(|path| PathFollower { progress: None, ..path }),
    "its way kept"
  );

  let turned: Vec3 = place(&stepper).direction;

  assert!(turned.y > 0.0, "{turned} turned to the striker");

  run(&mut stepper, 50);

  assert!(place(&stepper).position.distance(struck) > 0.4, "walks on");
  assert_eq!(
    path(&stepper).map(|path| path.goal),
    walked.map(|path| path.goal),
    "to the point it was going to"
  );
}

#[test]
fn a_creature_struck_saved_and_loaded_is_back_on_its_patrol_as_one_never_saved() {
  let mut stepper: LoopStepper<GameState> = walking();

  strike(&mut stepper, Vec3::new(-10.0, 0.0, 20.0));
  run(&mut stepper, REACTION_TICKS / 2);

  let tick: u64 = stepper.get_time().tick;
  let state: &GameState = stepper.get_state();
  let digest: GameStateDigest = GameStateDigest::of(tick, state);
  let body: Vec<u8> = state
    .take_saved()
    .encode(&state.static_data.get_state_keys())
    .expect("a save");

  run(&mut stepper, 400);

  let played_on: GameStateDigest = GameStateDigest::of(stepper.get_time().tick, stepper.get_state());

  stepper
    .restore(tick, |state: &mut GameState| {
      let (saved, notes): (GameSaved, Vec<StateReadNote>) = state.read_saved(&body)?;

      assert!(notes.is_empty(), "{notes:?}");

      state.load_saved(saved)
    })
    .expect("loaded");

  assert_eq!(GameStateDigest::of(tick, stepper.get_state()), digest);

  run(&mut stepper, 1);
  assert_eq!(velocity(&stepper), Vec3::ZERO, "still reacting to the hit saved");

  run(&mut stepper, 399);
  assert!(velocity(&stepper).length() > 1.0, "back on its patrol");
  assert_eq!(
    GameStateDigest::of(stepper.get_time().tick, stepper.get_state()),
    played_on
  );
}

#[test]
fn a_walker_told_to_attack_faces_its_target_along_its_way_and_lets_the_aim_go_with_the_order() {
  let mut stepper: LoopStepper<GameState> = walking();
  let started: Vec3 = place(&stepper).position;

  stepper.step([attack(Some(target_id()))]).expect("a step");
  run(&mut stepper, 200);

  let stood: ObjectPlace = place(&stepper);
  let target: Vec3 = stepper
    .get_state()
    .world
    .objects
    .get_place(target_id())
    .expect("the target's place")
    .position;
  let facing: Vec3 = ObjectPlace::get_facing(target - stood.position);

  assert!(stood.position.distance(started) > 1.0, "walked on");
  assert!(
    (stood.direction.y - facing.y).abs() < 0.05,
    "{} to {facing}",
    stood.direction
  );
  assert!(intent(&stepper).is_some_and(|intent| intent.aim.is_some()));

  stepper.step([attack(None)]).expect("a step");

  assert!(intent(&stepper).is_some_and(|intent| intent.aim.is_none()));

  run(&mut stepper, 200);

  let way: Vec3 = ObjectPlace::get_facing(velocity(&stepper));

  assert!(
    (place(&stepper).direction.y - way.y).abs() < 0.05,
    "facing its way again"
  );
}

#[test]
fn a_death_ends_what_moved_a_creature_and_leaves_it_where_it_fell() {
  let mut stepper: LoopStepper<GameState> = walking();

  stepper.step([attack(Some(target_id()))]).expect("a step");
  run(&mut stepper, 10);
  change(&mut stepper, |state, _| {
    state
      .world
      .objects
      .set_creature(walker_id(), ObjectCreature { health: 0.0 });
  });

  let fell: ObjectPlace = place(&stepper);

  run(&mut stepper, 1);

  let stores = &stepper.get_state().world.stores;

  assert_eq!(intent(&stepper), None, "the aim with it");
  assert!(!stores.navigation.routes.contains(walker_id()));
  assert!(!stores.navigation.paths.contains(walker_id()));
  assert!(!stores.attacks.contains(walker_id()));

  run(&mut stepper, 50);

  assert_eq!((place(&stepper), velocity(&stepper)), (fell, Vec3::ZERO));
}

#[test]
fn a_creature_has_a_mover_while_it_is_online() {
  // Too far off along the field for A-Life to bring it online itself.
  let member: ObjectId = ObjectId::of_index(40);
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, patrol_state());
  let mode =
    |stepper: &LoopStepper<GameState>| stepper.get_state().world.stores.movers.get(member).map(Mover::get_mode);

  run(&mut stepper, 1);
  assert_eq!(mode(&stepper), None, "offline");

  change(&mut stepper, |state, tick| {
    state.world.objects.bring_online(member, tick);
  });
  run(&mut stepper, 1);
  assert_eq!(mode(&stepper), Some(MovementMode::NavWalk));

  change(&mut stepper, |state, _| {
    state.world.objects.take_offline(member);
  });
  run(&mut stepper, 1);
  assert_eq!(mode(&stepper), None);
  assert_eq!(
    stepper.get_state().get_player_mover().map(Mover::get_mode),
    Some(MovementMode::Fly),
    "the player keeps its own"
  );
}

#[test]
fn the_player_stands_on_the_node_under_it_and_off_the_map_keeps_the_one_it_left() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, fall_state());
  let mut stand_at = |position: Vec3| {
    stepper
      .step([GameCommand::World(GameWorldCommand::Pose(MovementCamera::looking_at(
        position,
        position + Vec3::Z,
      )))])
      .expect("a step");

    let state: &GameState = stepper.get_state();
    let place: ObjectPlace = state.world.objects.get_place(player_id()).expect("a place");
    let under: Option<u32> = state
      .level
      .navigation_grid
      .as_ref()
      .and_then(|grid| grid.find_standing(place.position, None))
      .map(|ground| ground.level_vertex);

    (place.level_vertex, under)
  };

  let (near, near_under): (Option<u32>, Option<u32>) = stand_at(Vec3::new(0.0, 1.7, 30.0));
  let (far, far_under): (Option<u32>, Option<u32>) = stand_at(Vec3::new(3.0, 1.7, 40.0));

  assert!(near.is_some() && far.is_some() && near != far, "{near:?}, {far:?}");
  assert_eq!((near, far), (near_under, far_under));
  assert_eq!(stand_at(Vec3::new(100.0, 1.7, 40.0)), (far, None));
}

#[test]
fn a_jumping_player_keeps_the_node_it_left_until_it_lands() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, fall_state());
  let read = |stepper: &LoopStepper<GameState>| {
    let state: &GameState = stepper.get_state();
    let place: ObjectPlace = state.world.objects.get_place(player_id()).expect("a place");
    let grid: &NavigationGrid = state.level.navigation_grid.as_ref().expect("a map");

    (
      place.level_vertex,
      grid
        .find_standing(place.position, None)
        .map(|ground| ground.level_vertex),
    )
  };

  stepper.step([press(MovementAction::Forward, true)]).expect("a step");
  run(&mut stepper, 50);

  let (left, _) = read(&stepper);

  stepper.step([press(MovementAction::Up, true)]).expect("a step");
  run(&mut stepper, 30);

  let (jumping, under): (Option<u32>, Option<u32>) = read(&stepper);

  assert_ne!(under, left, "it jumps past the node it left");
  assert_eq!(jumping, left);

  run(&mut stepper, 100);

  let (landed, under): (Option<u32>, Option<u32>) = read(&stepper);

  assert_ne!(landed, left);
  assert_eq!(landed, under);
}
