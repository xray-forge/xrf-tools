//! Launched creatures and the player fall by the level's collision and go on from where they land.

use xray_gamemtl::GameMtlFile;
use xray_level::{LevelCformFace, LevelCformGeometry};
use xrf_game_contract::MoveInput;
use xrf_game_loop::LoopState;
use xrf_game_movement::{MovementEvent, MovementLanding, MovementMode, Mover, MoverEvent};
use xrf_game_objects::{ObjectId, ObjectPlace, TeleportCause};
use xrf_game_world::GameWorld;
use xrf_math::Vector3d;
use xrf_math::glam::{Quat, Vec3};
use xrf_physics::{ObstacleMotion, ObstaclePart, ObstaclePlace, ObstacleShape, PhysicsLevel, PhysicsWorld};

use crate::fixtures::fixture_falls::creature_shapes;
use crate::fixtures::fixture_states::{
  GRID_ROWS, follow_patrol, navigation_grid_over, patrol_state, player_id, static_data_mut, walker_id, walking_state,
  world_command,
};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::state::game_command::GameCommand;
use crate::state::game_event::GameEvent;
use crate::state::game_launch_command::GameLaunchCommand;
use crate::state::game_launch_error::GameLaunchError;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;
use crate::state::game_world_command::GameWorldCommand;

/// Metres, the largest drop of a link in a shipped map.
const LEDGE: f32 = 4.0;

/// Edge between two rows of the grid.
const LEDGE_END: f32 = 22.5;

const LEDGE_ROWS: u32 = 8;

/// Column and row 5.
const LEDGE_NODE: u32 = 5 * GRID_ROWS + 5;

/// Metres.
const CRATE_HEIGHT: f32 = 1.0;

/// The ledge is 40 m across, over a floor at `y = 0` if `has_floor`.
fn ledge(has_floor: bool) -> PhysicsWorld {
  let mut vertices: Vec<Vector3d<f32>> = Vec::new();
  let mut faces: Vec<LevelCformFace> = Vec::new();
  let mut add = |height: f32, from: f32, to: f32| {
    let base: u32 = vertices.len() as u32;

    vertices.extend(
      [(-20.0, from), (-20.0, to), (20.0, to), (20.0, from)].map(|(x, z): (f32, f32)| Vector3d { x, y: height, z }),
    );
    // Facing up.
    faces.extend([[0, 1, 2], [0, 2, 3]].map(|corners: [u32; 3]| LevelCformFace {
      vertices: corners.map(|corner| base + corner),
      material: 0,
      is_shadow_suppressed: false,
      is_wallmark_suppressed: false,
      sector: 0,
    }));
  };

  add(LEDGE, 10.0, LEDGE_END);

  if has_floor {
    add(0.0, -20.0, 80.0);
  }

  let geometry: LevelCformGeometry = LevelCformGeometry::new(vertices, faces).expect("the ledge");
  let materials: GameMtlFile = GameMtlFile::new(Vec::new(), Vec::new());

  PhysicsWorld::with_level(&PhysicsLevel::of_cform(&geometry, &materials).expect("the level")).expect("a world")
}

/// The grid covers the ledge and the floor, without the rows for which `is_missing` holds.
fn ledge_state(physics: PhysicsWorld, is_missing: impl Fn(u32) -> bool) -> GameState {
  let mut state: GameState = patrol_state();
  let place: ObjectPlace = state.world.objects.get_place(walker_id()).expect("a place");

  state.level.physics = physics;
  state.level.navigation_grid = Some(navigation_grid_over(|_, row| match row {
    row if row < LEDGE_ROWS => Some((LEDGE * 1000.0) as u16),
    row if is_missing(row) => None,
    _ => Some(0),
  }));
  static_data_mut(&mut state).creature_shapes = creature_shapes();
  state.world.objects.teleport_to(
    walker_id(),
    ObjectPlace {
      position: place.position.with_y(LEDGE),
      direction: ObjectPlace::get_facing(Vec3::Z),
      level_vertex: Some(LEDGE_NODE),
      ..place
    },
    TeleportCause::Pose,
  );

  state
}

/// The crate is `size` across and `gap` past the ledge, where the walker lands.
fn crate_state(size: f32, gap: f32) -> GameState {
  let mut physics: PhysicsWorld = ledge(true);
  let shape: ObstacleShape = ObstacleShape::new(&[ObstaclePart::Box {
    center: Vec3::Y * CRATE_HEIGHT / 2.0,
    rotation: Quat::IDENTITY,
    half_extents: Vec3::new(size, CRATE_HEIGHT, size) / 2.0,
  }])
  .expect("a crate");

  physics
    .create_obstacle(
      &shape,
      ObstacleMotion::Static,
      ObstaclePlace {
        position: Vec3::new(0.0, 0.0, LEDGE_END + gap + size / 2.0),
        rotation: Quat::IDENTITY,
      },
    )
    .expect("the crate stands");

  ledge_state(physics, |_| false)
}

fn launch(creature: ObjectId, forward: f32, up: f32) -> GameCommand {
  world_command(GameWorldCommand::Launch(GameLaunchCommand {
    creature: creature.get_raw(),
    forward,
    up,
  }))
}

fn mode(stepper: &SyncTestStepper, id: ObjectId) -> Option<MovementMode> {
  stepper.get_state().world.stores.movers.get(id).map(Mover::get_mode)
}

fn place(stepper: &SyncTestStepper) -> ObjectPlace {
  stepper
    .get_state()
    .world
    .objects
    .get_place(walker_id())
    .expect("the walker's place")
}

/// The patrol ends when its path fails.
fn is_patrolling(stepper: &SyncTestStepper) -> bool {
  stepper.get_state().world.stores.navigation.routes.contains(walker_id())
}

/// Waits two seconds at most.
fn land(stepper: &mut SyncTestStepper) -> Option<MovementLanding> {
  (0..200).find_map(|_| {
    stepper.step([]).into_iter().find_map(|event| match event {
      GameEvent::Movement(MoverEvent {
        mover,
        event: MovementEvent::Landing(landing),
      }) if mover == walker_id() => Some(landing),
      _ => None,
    })
  })
}

fn jump(create: impl Fn() -> GameState) -> SyncTestStepper {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(create);

  stepper.step([
    world_command(GameWorldCommand::Patrol(follow_patrol())),
    launch(walker_id(), 5.0, 6.0),
  ]);

  stepper
}

#[test]
fn lands_on_the_ground_under_a_ledge_and_walks_its_patrol_on() {
  let mut stepper: SyncTestStepper = jump(|| ledge_state(ledge(true), |_| false));

  assert_eq!(mode(&stepper, walker_id()), Some(MovementMode::Falling));

  let landing: MovementLanding = land(&mut stepper).expect("landed");
  let landed: ObjectPlace = place(&stepper);

  // Down 4 m from a rise at 6 m/s it meets the floor at 13.9 m/s after a second, 5 m on.
  assert!((landing.speed - 13.9).abs() < 0.3, "{landing:?}");
  assert!((landed.position.z - 25.1).abs() < 0.2, "{landed:?}");
  assert!(landing.feet.distance(landed.position) < 0.05, "{landing:?} {landed:?}");
  assert_eq!(
    landed.level_vertex.map(|vertex| vertex % GRID_ROWS),
    Some(LEDGE_ROWS + 2)
  );
  assert_eq!(mode(&stepper, walker_id()), Some(MovementMode::NavWalk));

  stepper.run([], 100);

  assert!(is_patrolling(&stepper));
  assert!(
    place(&stepper).position.distance(landed.position) > 0.8,
    "walked on to {:?}",
    place(&stepper)
  );
}

#[test]
fn hops_down_from_a_crate_it_lands_on_and_walks_its_patrol_on() {
  let mut stepper: SyncTestStepper = jump(|| crate_state(1.5, 1.8));
  let landing: MovementLanding = land(&mut stepper).expect("landed");

  assert!(
    (landing.feet.y - CRATE_HEIGHT).abs() < 0.05,
    "on the crate: {landing:?}"
  );
  assert!(place(&stepper).position.abs_diff_eq(landing.feet, 1e-6), "still there");

  let hopped: MovementLanding = land(&mut stepper).expect("landed again");

  assert!(hopped.feet.y.abs() < 0.05, "beside the crate: {hopped:?}");
  assert!(
    (1.0..2.6).contains(&hopped.feet.with_y(0.0).distance(landing.feet.with_y(0.0))),
    "{hopped:?}"
  );
  assert_eq!(mode(&stepper, walker_id()), Some(MovementMode::NavWalk));

  let landed: ObjectPlace = place(&stepper);

  stepper.run([], 100);

  assert!(is_patrolling(&stepper));
  assert!(place(&stepper).position.distance(landed.position) > 0.8);
}

#[test]
fn steps_down_to_the_floor_where_there_is_no_room_to_hop() {
  let mut stepper: SyncTestStepper = jump(|| crate_state(12.0, 0.1));

  land(&mut stepper).expect("landed");

  stepper.run([], 50);

  assert_eq!(mode(&stepper, walker_id()), Some(MovementMode::NavWalk));
  assert!(place(&stepper).position.y.abs() < 0.05, "{:?}", place(&stepper));
  assert!(is_patrolling(&stepper));
}

#[test]
fn keeps_its_path_and_asks_for_no_move_in_the_air() {
  let mut stepper: SyncTestStepper = jump(|| ledge_state(ledge(true), |_| false));

  stepper.step([]);

  let world: &GameWorld<GameStores> = &stepper.get_state().world;

  assert_eq!(
    world.stores.intents.get(walker_id()).map(|intent| intent.input),
    Some(MoveInput::Velocity(Vec3::ZERO))
  );
  assert!(world.stores.navigation.paths.contains(walker_id()));
}

#[test]
fn stands_a_creature_gone_offline_in_the_air_where_it_left_the_ground() {
  let stood: ObjectPlace = ledge_state(ledge(true), |_| false)
    .world
    .objects
    .get_place(walker_id())
    .expect("a place");
  let mut stepper: SyncTestStepper = jump(|| ledge_state(ledge(true), |_| false));

  stepper.run([], 50);

  assert!(place(&stepper).position.distance(stood.position) > 2.0, "in the air");

  stepper.edit(|state, _| {
    state.world.objects.take_offline(walker_id());
    state.apply_deferred();
  });

  assert!(
    place(&stepper).position.distance(stood.position) < 0.1,
    "{:?}",
    place(&stepper)
  );
}

#[test]
fn stands_where_it_lands_off_the_map_and_ends_its_patrol() {
  // The map has no floor for seven metres past the ledge, more than the walker can hop.
  let mut stepper: SyncTestStepper = jump(|| ledge_state(ledge(true), |row| row < LEDGE_ROWS + 7));

  land(&mut stepper).expect("landed");

  let landed: ObjectPlace = place(&stepper);

  assert!(
    landed.position.y.abs() < 0.05 && landed.position.z > LEDGE_END + 0.5,
    "{landed:?}"
  );

  stepper.run([], 50);

  assert!(!is_patrolling(&stepper), "no way leads on from there");
  assert_eq!(place(&stepper).position, landed.position);
}

#[test]
fn stands_a_creature_fallen_out_of_the_level_back_on_the_node_it_left() {
  let mut stepper: SyncTestStepper = jump(|| ledge_state(ledge(false), |_| false));
  let teleports: u64 = stepper.get_state().world.objects.get_teleports(walker_id()).count;

  for _ in 0..200 {
    if mode(&stepper, walker_id()) == Some(MovementMode::NavWalk) {
      break;
    }

    stepper.step([]);
  }

  let stood: ObjectPlace = place(&stepper);

  assert!(
    (stood.position.y - LEDGE).abs() < 0.01 && stood.position.z < LEDGE_END,
    "{stood:?}"
  );
  assert_eq!(
    stepper.get_state().world.objects.get_teleports(walker_id()).count,
    teleports + 1
  );
}

#[test]
fn throws_a_walking_player_off_its_feet_as_its_own_jump_does() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(walking_state);
  let feet = |stepper: &SyncTestStepper| {
    stepper
      .get_state()
      .get_player_body()
      .expect("the player's body")
      .get_feet()
  };

  // The player stands on the floor first.
  stepper.step([]);
  stepper.step([launch(player_id(), 0.0, 5.0)]);

  let mut highest: f32 = 0.0;

  for _ in 0..100 {
    stepper.step([]);
    highest = highest.max(feet(&stepper).y);
  }

  // Half of 5² over gravity.
  assert!((highest - 0.64).abs() < 0.05, "rose to {highest}");
  assert!(feet(&stepper).y.abs() < 0.05, "{}", feet(&stepper));
  assert_eq!(mode(&stepper, player_id()), Some(MovementMode::Walk));
}

/// Air slows only a player who holds a key.
#[test]
fn carries_a_thrown_player_at_the_speed_it_was_thrown_at() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(walking_state);

  stepper.step([]);
  stepper.step([launch(player_id(), 0.6, 3.0)]);

  stepper.run([], 100);

  let thrown: f32 = stepper
    .get_state()
    .get_player_body()
    .expect("the player's body")
    .get_feet()
    .z;

  // Twice 3 over gravity, 0.31 s.
  assert!((0.15..0.25).contains(&thrown), "thrown {thrown} m");
}

#[test]
fn refuses_to_launch_what_nothing_moves() {
  let mut state: GameState = patrol_state();

  // A stalker offline, and no object.
  for creature in [ObjectId::of_index(40).get_raw(), 999] {
    assert_eq!(
      state.launch(GameLaunchCommand {
        creature,
        forward: 0.0,
        up: 1.0,
      }),
      Err(GameLaunchError::NoMover { creature })
    );
  }
}
