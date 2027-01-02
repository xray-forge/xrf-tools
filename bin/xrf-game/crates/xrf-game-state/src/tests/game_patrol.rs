use std::sync::Arc;

use xrf_game_animation::{CreatureCycle, CreatureMotion};
use xrf_game_loop::LoopState;
use xrf_game_navigation::PatrolRouteType;
use xrf_game_objects::{ObjectId, ObjectPlace};
use xrf_game_script::{EventDefinitions, GameAction, GameObjectApi, ResurrectAction, ScriptEvent, ScriptModule};
use xrf_math::glam::Vec3;
use xrf_navigation_mesh::NavigationMesh;

use crate::fixtures::combat_fixtures::{STALKER_DEFINITIONS, set_health};
use crate::fixtures::definition_fixtures::{DAMAGE_TYPES, read_definitions};
use crate::fixtures::fixture_states::{
  PATROL, follow_patrol, ground_mesh, ground_mesh_over, patrol_state, run_action, squad_id, squad_members, squad_state,
  static_data_mut, walk_patrol, walker_id,
};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::script::resolved_hooks::ResolvedHooks;
use crate::spawn::game_definitions::GameDefinitions;
use crate::state::game_command::GameCommand;
use crate::state::game_state::GameState;
use crate::state::game_static_data::GameStaticData;

/// Tick at which a session's order to follow the patrol comes.
const FOLLOWED: u64 = 10;

/// Ticks a session plays on after its order to stop.
const STOOD: u64 = 50;

fn walker_at(stepper: &SyncTestStepper) -> Vec3 {
  stepper
    .get_state()
    .world
    .objects
    .get_records()
    .get(walker_id())
    .expect("the walker's record")
    .position
}

/// Plays a session in which `object` follows the patrol until the tick `stopped`.
fn step_session(
  create: impl Fn() -> GameState,
  object: ObjectId,
  stopped: u64,
  mut observe: impl FnMut(u64, &SyncTestStepper),
) -> SyncTestStepper {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(create);

  for tick in 0..=stopped + STOOD {
    let command: Option<GameCommand> = if tick == FOLLOWED {
      Some(walk_patrol(object, PATROL))
    } else {
      (tick == stopped).then(|| run_action("stop_patrol", Some(object), &[]))
    };

    stepper.step(command);
    observe(tick, &stepper);
  }

  stepper
}

#[test]
fn walks_a_squad_that_follows_a_patrol_until_it_stops() {
  // The nearer follower comes up into its slot after some 600 ticks.
  const STOPPED: u64 = 700;

  let start: Vec3 = walker_at(&SyncTestStepper::new(squad_state));
  let mut followers_walked: bool = false;
  let walked: SyncTestStepper = step_session(squad_state, squad_id(), STOPPED, |tick, stepper| {
    let state: &GameState = stepper.get_state();

    if tick == STOPPED - 1 {
      // Both followers are in their slots behind the walking commander, and the squad's record is on it.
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
      // From 20 m and 40 m away, each came more than 10 m closer.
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
  assert!(walker_at(&walked).distance(start) > 3.0);
  assert!(walked.get_state().world.stores.navigation.slots.is_empty());
  assert!(walked.get_state().world.stores.navigation.paths.is_empty());
}

#[test]
fn walks_a_creature_that_follows_a_patrol_until_it_stops() {
  // It turns at the patrol's first point after some 200 ticks, and walks on to the next.
  const STOPPED: u64 = 300;

  let start: Vec3 = walker_at(&SyncTestStepper::new(patrol_state));
  let mut stopped_at: Vec3 = start;
  let stepper: SyncTestStepper = step_session(patrol_state, walker_id(), STOPPED, |tick, stepper| {
    if tick == STOPPED {
      stopped_at = walker_at(stepper);
    }
  });

  // It walked past the first point, which is level with its start along z, then stayed where it stopped.
  assert!(stopped_at.z > start.z + 0.5, "{start} to {stopped_at}");
  assert_eq!(walker_at(&stepper), stopped_at);
  assert!(stepper.get_state().world.stores.navigation.routes.is_empty());
}

#[test]
fn a_squad_walks_on_under_its_next_member_when_its_commander_dies() {
  let [commander, second, third] = squad_members();
  let kill = |member: ObjectId| run_action("set_health", Some(member), &[("health", "0")]);
  let mut stepper: SyncTestStepper = SyncTestStepper::new(squad_state);

  stepper.step([walk_patrol(squad_id(), PATROL)]);
  stepper.run([], 10);

  let point: Option<u32> = stepper
    .get_state()
    .world
    .stores
    .navigation
    .routes
    .get(commander)
    .map(|route| route.point);

  stepper.step([kill(commander)]);

  let state: &GameState = stepper.get_state();

  assert_eq!(state.world.objects.get_group_members(squad_id()), [second, third]);
  assert_eq!(
    state
      .world
      .stores
      .navigation
      .routes
      .iter()
      .map(|(id, route)| (id, Some(route.point)))
      .collect::<Vec<_>>(),
    [(second, point)]
  );
  assert_eq!(
    state
      .world
      .stores
      .navigation
      .slots
      .iter()
      .map(|(id, slot)| (id, slot.commander))
      .collect::<Vec<_>>(),
    [(third, second)]
  );

  // The squad takes a new order, and the last two dying at once leave none.
  stepper.step([walk_patrol(squad_id(), PATROL)]);
  stepper.step([kill(second), kill(third)]);

  let state: &GameState = stepper.get_state();

  assert!(!state.world.objects.get_records().contains(squad_id()));
  assert!(state.world.objects.get_records().contains(third));
  stepper.run([], 2);
  assert!(stepper.get_state().world.stores.navigation.routes.is_empty());
}

#[test]
fn a_squad_keeps_its_walk_when_a_follower_on_one_of_its_own_dies() {
  let [commander, second, third] = squad_members();
  let mut stepper: SyncTestStepper = SyncTestStepper::new(squad_state);

  // The third goes off alone, and nobody takes its walk over.
  stepper.step([walk_patrol(third, PATROL)]);
  stepper.step([run_action("set_health", Some(third), &[("health", "0")])]);
  stepper.run([], 2);

  let state: &GameState = stepper.get_state();

  assert_eq!(state.world.objects.get_group_members(squad_id()), [commander, second]);
  assert!(state.world.stores.navigation.routes.is_empty());
  assert!(state.world.stores.navigation.slots.is_empty());
}

#[test]
fn a_walk_ordered_for_the_commander_alone_ends_with_it() {
  let [commander, second, third] = squad_members();
  let mut stepper: SyncTestStepper = SyncTestStepper::new(squad_state);

  stepper.step([walk_patrol(commander, PATROL)]);
  stepper.step([run_action("set_health", Some(commander), &[("health", "0")])]);

  let state: &GameState = stepper.get_state();

  assert_eq!(state.world.objects.get_group_members(squad_id()), [second, third]);
  assert!(state.world.stores.navigation.routes.is_empty());
}

#[test]
fn a_squad_walks_on_without_a_commander_that_a_script_brings_back_as_a_hit_kills_it() {
  let [commander, second, third] = squad_members();
  let mut stepper: SyncTestStepper = SyncTestStepper::new(|| {
    let mut game: GameState = squad_state();
    let mut module: ScriptModule = ScriptModule::new("test");

    module.add_named_handler(
      "resurrect",
      "death",
      Arc::new(|api: &mut GameObjectApi<'_>, event: &ScriptEvent| {
        let object: ObjectId = event.get_subject().expect("a subject");

        Ok(ResurrectAction { health: 1.0 }.run(api, object)?)
      }),
    );
    game.hooks = ResolvedHooks::resolve(&[module], &EventDefinitions::default()).expect("the script's hooks");

    let definitions: GameDefinitions = read_definitions(&format!("{DAMAGE_TYPES}{STALKER_DEFINITIONS}"));
    let configs: &mut GameStaticData = static_data_mut(&mut game);

    configs.facts = Arc::clone(&definitions.facts);
    set_health(configs, &definitions);

    game
  });

  stepper.step([walk_patrol(squad_id(), PATROL)]);
  stepper.step([run_action(
    "hit",
    Some(commander),
    &[("damage_type", "bullet"), ("power", "50")],
  )]);
  stepper.run([], 2);

  let state: &GameState = stepper.get_state();
  let routes: Vec<ObjectId> = state.world.stores.navigation.routes.iter().map(|(id, _)| id).collect();

  assert!(state.world.objects.is_alive(commander));
  assert_eq!(state.world.objects.get_group_members(squad_id()), [second, third]);
  assert_eq!(routes, [second]);
}

#[test]
fn a_creature_follows_a_patrol_by_the_route_it_is_told() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(patrol_state);

  stepper.step([run_action(
    "walk_patrol",
    Some(walker_id()),
    &[("patrol", PATROL), ("route", "stop")],
  )]);

  let routes = &stepper.get_state().world.stores.navigation.routes;

  assert_eq!(
    routes.get(walker_id()).map(|route| route.route_type),
    Some(PatrolRouteType::Stop)
  );
}

#[test]
fn a_following_creature_plays_its_walk_from_the_tick_it_set_off() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(patrol_state);
  let motion_at = |stepper: &SyncTestStepper| -> CreatureMotion {
    stepper
      .get_state()
      .get_frame()
      .poses
      .iter()
      .find(|pose| pose.id == walker_id())
      .and_then(|pose| pose.motion.clone())
      .expect("the walker's motion")
  };

  stepper.step([]);

  let standing: CreatureMotion = motion_at(&stepper);

  stepper.step([follow_patrol()]);

  stepper.run([], 30);

  let walking: CreatureMotion = motion_at(&stepper);

  stepper.run([], 30);

  assert_eq!((standing.cycle, standing.started), (CreatureCycle::Idle, 0));
  assert_eq!(walking.cycle, CreatureCycle::Walk);
  assert!(walking.started > standing.started);
  assert_eq!(motion_at(&stepper).started, walking.started, "the walk plays on");
}

/// Follows for a second and a half.
fn follow_on(navigation_mesh: Option<Arc<NavigationMesh>>) -> ObjectPlace {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(|| {
    let mut state: GameState = patrol_state();

    state.level.navigation_mesh = navigation_mesh.clone();

    state
  });

  stepper.step([follow_patrol()]);

  stepper.run([], 150);

  assert_eq!(
    stepper.get_state().world.stores.navigation.routes.contains(walker_id()),
    stepper.get_state().level.navigation_mesh.is_some(),
    "a walk that cannot be made ends"
  );

  stepper
    .get_state()
    .world
    .objects
    .get_place(walker_id())
    .expect("the walker's place")
}

#[test]
fn walks_a_creature_on_the_levels_mesh_and_stands_it_without_one() {
  let walked: ObjectPlace = follow_on(Some(ground_mesh(0.25)));
  let start: Vec3 = Vec3::new(0.0, 0.0, 20.0);

  assert!(walked.position.distance(start) > 1.0, "{}", walked.position);
  assert!((walked.position.y - 0.25).abs() < 1e-4, "{}", walked.position);
  assert_eq!(follow_on(None).position, start);
}

#[test]
fn a_creature_that_comes_online_beside_the_ground_is_put_on_it_and_walks() {
  let on_roof: ObjectId = ObjectId::of_index(3);
  let roof: Vec3 = Vec3::new(0.0, 10.0, 30.0);
  let (mut stepper, ()): (SyncTestStepper, ()) = SyncTestStepper::new_in_any_order(|| {
    let mut state: GameState = patrol_state();

    // No ground from z 44.5 to 47.5.
    state.level.navigation_mesh = Some(ground_mesh_over(|_, row| (!(30..33).contains(&row)).then_some(0.0)));
    state.world.objects.bring_online(on_roof, 0);

    for (id, position) in [(walker_id(), Vec3::new(0.0, 0.5, 45.5)), (on_roof, roof)] {
      let place: ObjectPlace = state.world.objects.get_place(id).expect("a place");

      state.world.objects.move_to(id, ObjectPlace { position, ..place });
    }

    (state, ())
  });

  stepper.step([]);

  let put: Vec3 = walker_at(&stepper);

  assert!(put.abs_diff_eq(Vec3::new(0.0, 0.0, 44.5), 1e-3), "put at {put}");
  assert_eq!(
    stepper
      .get_state()
      .world
      .objects
      .get_place(on_roof)
      .expect("a place")
      .position,
    roof
  );

  stepper.run([follow_patrol()], 200);

  assert!(walker_at(&stepper).z < put.z - 1.0);
}
