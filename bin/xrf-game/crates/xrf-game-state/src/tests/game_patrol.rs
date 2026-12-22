use xrf_game_animation::{CreatureCycle, CreatureMotion};
use xrf_game_loop::{LoopState, LoopStepper};
use xrf_game_navigation::{NavigationGrid, PatrolCommand, PatrolRouteType};
use xrf_game_objects::ObjectPlace;
use xrf_math::glam::Vec3;

use crate::fixtures::fixture_digests::{assert_same_digests, take_digests};
use crate::fixtures::fixture_states::{
  GRID_ROWS, PATROL, STEP, follow_patrol, navigation_grid, patrol_state, squad_id, squad_members, squad_state,
  walker_id,
};
use crate::state::digest::game_state_digests::GameStateDigests;
use crate::state::game_command::GameCommand;
use crate::state::game_state::GameState;
use crate::state::game_world_command::GameWorldCommand;

/// Length of a session in ticks.
const TICKS: u64 = 1_000;

/// Tick the walk starts at.
const FOLLOWED: u64 = 10;

/// Tick the walk stops at.
const STOPPED: u64 = 700;

/// Returns the session's commands at `tick`: the walker follows the patrol, then stops.
fn commands_at(tick: u64) -> Vec<GameCommand> {
  match tick {
    FOLLOWED => vec![GameCommand::World(GameWorldCommand::Patrol(follow_patrol()))],
    STOPPED => vec![GameCommand::World(GameWorldCommand::Patrol(PatrolCommand::Stop {
      object: walker_id().get_raw(),
    }))],
    _ => Vec::new(),
  }
}

/// Returns where the walker stands in `stepper`'s state.
fn walker_at(stepper: &LoopStepper<GameState>) -> Vec3 {
  stepper
    .get_state()
    .world
    .objects
    .get_records()
    .get(walker_id())
    .expect("the walker's record")
    .position
}

/// Returns the squad session's commands at `tick`: the squad follows the patrol, then stops.
fn squad_commands_at(tick: u64) -> Vec<GameCommand> {
  match tick {
    FOLLOWED => vec![GameCommand::World(GameWorldCommand::Patrol(PatrolCommand::Follow {
      object: squad_id().get_raw(),
      patrol: String::from(PATROL),
      route_type: PatrolRouteType::Continue,
    }))],
    STOPPED => vec![GameCommand::World(GameWorldCommand::Patrol(PatrolCommand::Stop {
      object: squad_id().get_raw(),
    }))],
    _ => Vec::new(),
  }
}

/// A session stepped to its end, with its state's digests on the way.
struct Session {
  stepper: LoopStepper<GameState>,
  digests: Vec<GameStateDigests>,
}

/// Steps `game` [`TICKS`] ticks taking the commands of `commands_at`, showing `observe` each step.
fn step_session(
  game: GameState,
  commands_at: fn(u64) -> Vec<GameCommand>,
  mut observe: impl FnMut(u64, &LoopStepper<GameState>),
) -> Session {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, game);
  let mut digests: Vec<GameStateDigests> = Vec::new();

  for tick in 0..TICKS {
    stepper.step(commands_at(tick)).expect("a step");
    digests.extend(take_digests(&stepper));
    observe(tick, &stepper);
  }

  Session { stepper, digests }
}

#[test]
fn walks_a_squads_follow_and_stop_to_the_same_digests_every_time() {
  let start: Vec3 = walker_at(&LoopStepper::new(STEP, squad_state()));
  let mut followers_walked: bool = false;
  let walked: Session = step_session(squad_state(), squad_commands_at, |tick, stepper| {
    let state: &GameState = stepper.get_state();

    if tick == STOPPED - 1 {
      // Both followers hold their slots behind the walking commander, the squad's record on it.
      assert_eq!(
        state
          .world
          .stores
          .navigation
          .slots
          .iter()
          .map(|(id, slot)| (id, slot.index))
          .collect::<Vec<_>>(),
        [(squad_members()[1], 0), (squad_members()[2], 1)]
      );
      assert_eq!(
        state
          .world
          .objects
          .get_records()
          .get(squad_id())
          .map(|record| record.position),
        Some(walker_at(stepper))
      );
      // From 20 m and 40 m off, each ran more than 10 m nearer.
      followers_walked = squad_members()[1..].iter().zip([20.0, 40.0]).all(|(member, start)| {
        let at: Vec3 = state
          .world
          .objects
          .get_records()
          .get(*member)
          .expect("a member")
          .position;

        at.distance(walker_at(stepper)) < start - 10.0
      });
    }
  });

  assert!(followers_walked, "the followers came up behind their commander");
  assert!(walker_at(&walked.stepper).distance(start) > 3.0);
  assert!(walked.stepper.get_state().world.stores.navigation.slots.is_empty());
  assert!(walked.stepper.get_state().world.stores.navigation.paths.is_empty());

  let again: Session = step_session(squad_state(), squad_commands_at, |_, _| {});

  assert_same_digests(&walked.digests, &again.digests, TICKS);
  assert_eq!(walker_at(&again.stepper), walker_at(&walked.stepper));
}

#[test]
fn walks_a_follow_and_a_stop_to_the_same_digests_every_time() {
  let start: Vec3 = walker_at(&LoopStepper::new(STEP, patrol_state()));
  let mut stopped_at: Vec3 = start;
  let walked: Session = step_session(patrol_state(), commands_at, |tick, stepper| {
    if tick == STOPPED {
      stopped_at = walker_at(stepper);
    }
  });
  let stepper: &LoopStepper<GameState> = &walked.stepper;

  // The walker walked several metres while it followed, and stood where the stop found it.
  assert!(stopped_at.distance(start) > 3.0, "{start} to {stopped_at}");
  assert_eq!(walker_at(stepper), stopped_at);
  assert!(stepper.get_state().world.stores.navigation.routes.is_empty());

  let again: Session = step_session(patrol_state(), commands_at, |_, _| {});

  assert_same_digests(&walked.digests, &again.digests, TICKS);
  assert_eq!(walker_at(&again.stepper), stopped_at);
}

#[test]
fn a_following_creature_plays_its_walk_from_the_tick_it_set_off() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, patrol_state());
  let motion_at = |stepper: &LoopStepper<GameState>| -> CreatureMotion {
    stepper
      .get_state()
      .get_frame()
      .poses
      .iter()
      .find(|pose| pose.id == walker_id())
      .and_then(|pose| pose.motion.clone())
      .expect("the walker's motion")
  };

  stepper.step([]).expect("a step");

  let standing: CreatureMotion = motion_at(&stepper);

  stepper
    .step([GameCommand::World(GameWorldCommand::Patrol(follow_patrol()))])
    .expect("a step");

  for _ in 0..30 {
    stepper.step([]).expect("a step");
  }

  let walking: CreatureMotion = motion_at(&stepper);

  for _ in 0..30 {
    stepper.step([]).expect("a step");
  }

  assert_eq!((standing.cycle, standing.started), (CreatureCycle::Idle, 0));
  assert_eq!(walking.cycle, CreatureCycle::Walk);
  assert!(walking.started > standing.started);
  assert_eq!(motion_at(&stepper).started, walking.started, "the walk plays on");
}

/// Follows the patrol for three seconds on a level of `navigation_grid`, answering where the walker then stands.
fn follow_on(navigation_grid: Option<NavigationGrid>) -> ObjectPlace {
  let mut state: GameState = patrol_state();

  state.level.navigation_grid = navigation_grid;

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, state);

  stepper
    .step([GameCommand::World(GameWorldCommand::Patrol(follow_patrol()))])
    .expect("a step");

  for _ in 0..300 {
    stepper.step([]).expect("a step");
  }

  assert_eq!(
    stepper.get_state().world.stores.navigation.routes.contains(walker_id()),
    stepper.get_state().level.navigation_grid.is_some(),
    "a walk that cannot be made ends"
  );

  stepper
    .get_state()
    .world
    .objects
    .get_place(walker_id())
    .expect("the walker's place")
}

/// The level's AI map is the ground creatures walk on: it stands them on its plane and names the node under them, and
/// on a level without one they stand.
#[test]
fn walks_a_creature_on_the_levels_ai_map_and_stands_it_without_one() {
  let walked: ObjectPlace = follow_on(Some(navigation_grid(250)));
  let start: Vec3 = Vec3::new(0.0, 0.0, 20.0);

  assert!(walked.position.distance(start) > 1.0, "{}", walked.position);
  assert!((walked.position.y - 0.25).abs() < 1e-4, "{}", walked.position);

  let column: u32 = (walked.position.x + 5.0 + 0.5).floor() as u32;
  let row: u32 = (walked.position.z - 15.0 + 0.5).floor() as u32;

  assert_eq!(walked.level_vertex, Some(column * GRID_ROWS + row));
  assert_eq!(follow_on(None).position, start);
}
