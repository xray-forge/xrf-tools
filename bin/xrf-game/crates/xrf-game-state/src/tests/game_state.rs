use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_collections::BTreeMap;
use xrf_game_animation::{AnimationConfig, CreatureGait, CreatureGaits, CreatureKind};
use xrf_game_contract::{CreatureType, MovementAction, MovementHeading, MovementInputKind};
use xrf_game_graph::{GraphVertexId, LevelId};
use xrf_game_loop::{GameLoop, LoopClock, LoopFrame, LoopModelRead, LoopSession, LoopState, LoopStepper};
use xrf_game_movement::{MovementCamera, MovementError, MovementInput, WalkMode, WalkStance};
use xrf_game_objects::{
  EntityName, ObjectCreature, ObjectId, ObjectPlace, ObjectRecord, ObjectRegistry, ObjectSwitching, ObjectTeleports,
  ObjectVisual, PlacementKey, TeleportCause, TeleportKind,
};
use xrf_game_world::{GameWorld, Store};
use xrf_math::glam::Vec3;
use xrf_navigation_mesh::NavigationMesh;
use xrf_visual::ObjectLight;

use crate::fixtures::definition_fixtures::{read_definitions, read_level_contents};
use crate::fixtures::fixture_states::{
  ARRIVAL, LEVEL, NEXT_LEVEL, SPAWN_LEVEL, assert_near, ground_mesh, holds_player, latest_frame, next_level,
  place_player_record, player_control, player_id, press, record, state, static_data_mut, stepper, travel_state,
  walking_state, world_command,
};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::model::arrival::game_arrival_model::GameArrivalModel;
use crate::model::arrival::game_arrival_model_read::GameArrivalModelRead;
use crate::model::arrival::game_arrival_object::GameArrivalObject;
use crate::spawn::game_definitions::GameDefinitions;
use crate::spawn::level::level_contents::LevelContents;
use crate::state::game_control::GameControl;
use crate::state::game_error::GameError;
use crate::state::game_frame::GameFrame;
use crate::state::game_progress::GameProgress;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;
use crate::state::game_world_command::GameWorldCommand;
use crate::state::level::game_level_entry::GameLevelEntry;
use crate::state::level::game_level_error::GameLevelError;
use crate::time::game_time_command::GameTimeCommand;

/// Upper bound of every wait, so a broken contract fails instead of hanging.
const WAIT: Duration = Duration::from_secs(10);

struct Replay {
  frames: Vec<LoopFrame<GameFrame>>,
  world: GameWorld<GameStores>,
  progress: GameProgress,
}

fn input(milliseconds: u64, kind: MovementInputKind) -> GameControl {
  GameControl::Input(MovementInput {
    at: Duration::from_millis(milliseconds),
    kind,
  })
}

#[test]
fn declares_each_jump_of_the_player_in_its_frame_with_its_kind_and_none_for_a_move() {
  let mut stepper: LoopStepper<GameState> = stepper();

  stepper.step([]).expect("a step");

  let before: LoopFrame<GameFrame> = stepper.get_frame();
  let near: Vec3 = before.state.camera.position + Vec3::X;

  stepper
    .step([
      world_command(GameWorldCommand::Pose(MovementCamera::looking_at(near, near + Vec3::Z))),
      press(MovementAction::Forward, true),
    ])
    .expect("a step");

  let stood: LoopFrame<GameFrame> = stepper.get_frame();

  assert_eq!(stood.state.teleports.count, before.state.teleports.count + 1);
  assert_eq!(
    GameFrame::find_teleport(&before, &stood),
    Some(TeleportKind::Snap),
    "stood a metre off"
  );
  assert!(stood.state.held.is_held(MovementAction::Forward));

  stepper.step([]).expect("a step");

  let moved: LoopFrame<GameFrame> = stepper.get_frame();

  assert_eq!(GameFrame::find_teleport(&stood, &moved), None, "flown on from there");
  assert!(moved.state.held.is_held(MovementAction::Forward), "held until let go");

  let far: Vec3 = moved.state.camera.position + Vec3::Z * (TeleportCause::SNAP_RANGE * 3.0);

  stepper
    .step([world_command(GameWorldCommand::Pose(MovementCamera::looking_at(
      far,
      far + Vec3::Z,
    )))])
    .expect("a step");

  let cut: LoopFrame<GameFrame> = stepper.get_frame();

  assert_eq!(
    GameFrame::find_teleport(&moved, &cut),
    Some(TeleportKind::Cut),
    "stood past the snap range"
  );
  assert_eq!(
    GameFrame::find_teleport(&before, &cut),
    Some(TeleportKind::Cut),
    "the strongest across the frames between"
  );

  // A load is always a cut.
  let tick: u64 = stepper.get_time().tick;

  stepper.restore(tick, |_| Ok(())).expect("a load");

  let loaded: LoopFrame<GameFrame> = stepper.get_frame();

  assert_eq!(loaded.state.teleports, cut.state.teleports);
  assert_eq!(GameFrame::find_teleport(&cut, &loaded), Some(TeleportKind::Cut));
}

#[test]
fn counts_the_players_teleports_in_the_registry_and_poses_each_object_with_its_own() {
  let mut stepper: LoopStepper<GameState> = stepper();
  let camera: MovementCamera = MovementCamera::looking_at(Vec3::new(1.0, 2.0, 3.0), Vec3::new(1.0, 2.0, 9.0));

  stepper.step([press(MovementAction::Forward, true)]).expect("a step");
  stepper.step([]).expect("a step");

  // Teleported once at the start and only moved since.
  assert_eq!(stepper.get_state().world.objects.get_teleports(player_id()).count, 1);

  stepper
    .step([world_command(GameWorldCommand::Pose(camera))])
    .expect("a step");

  let frame: LoopFrame<GameFrame> = stepper.get_frame();
  let objects: &ObjectRegistry = &stepper.get_state().world.objects;

  assert_eq!(objects.get_teleports(player_id()).count, 2);
  assert_eq!(frame.state.teleports.count, 2);
  // It stood there and flew on for a step with forward held, and its record went along.
  assert!(objects.get_place(player_id()).is_some_and(|place| {
    place.position.abs_diff_eq(frame.state.feet, 1e-5) && place.position.distance(camera.position) < 0.2
  }));

  // Of the other objects, only the one teleported has a count.
  let mut state: GameState = state();
  let teleported: ObjectId = ObjectId::of_index(3);
  let place: ObjectPlace = ObjectPlace {
    position: Vec3::new(0.0, 0.0, 70.0),
    ..state.world.objects.get_place(teleported).expect("a place")
  };

  assert!(state.world.objects.teleport_to(teleported, place, TeleportCause::Pose));

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), state);

  stepper.step([]).expect("a step");

  let counts: Vec<(u32, ObjectTeleports)> = stepper
    .get_frame()
    .state
    .poses
    .iter()
    .map(|pose| (pose.id.get_index(), pose.teleports))
    .filter(|(_, teleports)| *teleports != ObjectTeleports::default())
    .collect();
  let cut: ObjectTeleports = ObjectTeleports { count: 1, cuts: 1 };

  // 70 m away is a cut; the player has its own from the level start.
  assert_eq!(counts, [(3, cut), (50, cut)]);
}

#[test]
fn releases_an_object_from_every_table_of_the_state() {
  let mut state: GameState = state();
  let released: ObjectId = ObjectId::of_index(2);
  let place: ObjectPlace = state.world.objects.get_place(released).expect("a place");

  state.world.objects.bring_online(released, 0);
  assert!(state.world.objects.teleport_to(released, place, TeleportCause::Pose));
  assert!(state.release(released));
  assert!(!state.release(released));

  let objects: &ObjectRegistry = &state.world.objects;

  assert!(objects.get_lifecycle().is_empty(), "the release was handed on");
  assert!(objects.get_records().get(released).is_none());
  assert!(!objects.is_online(released));
  assert_eq!(objects.get_teleports(released).count, 0);
  assert!(!objects.get_level_objects(*LEVEL).any(|id| id == released));
}

#[test]
fn hands_on_what_was_done_to_objects_before_a_command_and_in_each_step() {
  let mut state: GameState = state();

  state.world.objects.bring_online(ObjectId::of_index(2), 0);
  assert!(!state.world.objects.get_lifecycle().is_empty());

  // The loop may request pending changes at any time.
  state.apply_deferred();
  assert!(state.world.objects.get_lifecycle().is_empty());

  // A change before a command is passed on with it, and A-Life's switches after its step.
  state.world.objects.bring_online(ObjectId::of_index(3), 0);

  let online: usize = state.world.objects.get_online().len();
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), state);

  stepper
    .step([world_command(GameWorldCommand::Time(GameTimeCommand::SetFactor {
      factor: 2.0,
    }))])
    .expect("a step");

  let objects: &ObjectRegistry = &stepper.get_state().world.objects;

  assert!(objects.get_online().len() > online);
  assert!(objects.get_lifecycle().is_empty());
}

#[test]
fn routes_a_command_to_its_system_and_publishes_the_camera() {
  let mut stepper: LoopStepper<GameState> = stepper();
  let camera: MovementCamera = MovementCamera::looking_at(Vec3::new(1.0, 2.0, 3.0), Vec3::new(1.0, 2.0, 9.0));

  stepper
    .step([world_command(GameWorldCommand::Pose(camera))])
    .expect("a step");

  assert_eq!(stepper.get_frame().state.camera, camera);
  assert_eq!(
    *stepper
      .get_state()
      .get_player_body()
      .expect("the player's body")
      .get_camera(),
    camera
  );
}

#[test]
fn runs_the_games_own_time_by_its_ticks() {
  let mut stepper: LoopStepper<GameState> = stepper();
  let start: f32 = stepper.get_frame().state.time_of_day;

  for _ in 0..100 {
    stepper.step([]).expect("a step");
  }

  // One second at ten game seconds per second.
  assert_eq!(stepper.get_state().progress.time.get_elapsed(), 10_000);
  assert!((stepper.get_frame().state.time_of_day - start - 10.0).abs() < 1e-3);
}

/// `time_of_day` is in seconds and `elapsed` in game milliseconds.
fn frame_at(tick: u64, time_of_day: f32, elapsed: u64) -> LoopFrame<GameFrame> {
  let mut frame: LoopFrame<GameFrame> = latest_frame(tick);

  frame.state.time_of_day = time_of_day;
  frame.state.elapsed = elapsed;

  frame
}

#[test]
fn runs_the_day_forward_across_midnight_between_frames() {
  let time: f32 = GameFrame::blend_time_of_day(&frame_at(4, 86_399.99, 40), &frame_at(5, 0.01, 50), 0.5);

  assert!(time.abs() < 1e-2, "{time} is not midnight");
}

#[test]
fn shows_no_hour_the_clock_was_set_past() {
  let morning: LoopFrame<GameFrame> = frame_at(4, 9.0 * 3600.0, 40);
  let noon: LoopFrame<GameFrame> = frame_at(5, 12.0 * 3600.0, 40 + 3 * 3_600_000 + 10);
  let mut loaded: LoopFrame<GameFrame> = frame_at(5, 15.0 * 3600.0, 50);

  loaded.restores = 1;

  assert_eq!(
    GameFrame::blend_time_of_day(&morning, &noon, 0.25),
    noon.state.time_of_day
  );
  assert_eq!(
    GameFrame::blend_time_of_day(&morning, &loaded, 0.25),
    loaded.state.time_of_day
  );
}

#[test]
fn switches_objects_online_around_the_player_as_it_flies_and_writes_its_record() {
  let mut stepper: LoopStepper<GameState> = stepper();

  stepper.step([]).expect("a step");

  // Within 135 m of the origin: the objects at 0 to 120 m and the player, in id order.
  let poses: Vec<u32> = stepper
    .get_frame()
    .state
    .poses
    .iter()
    .map(|pose| pose.id.get_index())
    .collect();

  assert_eq!(poses, vec![0, 1, 2, 3, 4, 5, 6, 50]);

  // Fly forward at 10 m/s for 30 s; A-Life sweeps every 265 ms.
  stepper.step([press(MovementAction::Forward, true)]).expect("a step");

  for _ in 0..3_000 {
    stepper.step([]).expect("a step");
  }

  let camera_z: f32 = stepper.get_frame().state.camera.position.z;
  let world: &GameWorld<GameStores> = &stepper.get_state().world;
  let online: Vec<u32> = world
    .objects
    .get_online()
    .iter()
    .map(|(id, _)| id.get_index())
    .collect();
  let player: &ObjectRecord = world
    .objects
    .get_records()
    .get(player_id())
    .expect("the player's record");

  // At about 300 m: those within 135 m are online, those more than 165 m behind are not.
  assert!((camera_z - 300.0).abs() < 1.0, "{camera_z}");
  assert!(online.contains(&15) && online.contains(&21));
  assert!(!online.contains(&0) && !online.contains(&6));
  // 160 m behind is between the two distances, so it stays online.
  assert!(online.contains(&7));
  // In flight, the player's record is at the camera.
  assert_near(player.position, stepper.get_frame().state.camera.position);
}

/// Breaks on wall clock reads, hash map order or unseeded randomness. Physics is compared through what it moves.
#[test]
fn steps_a_recorded_session_to_the_same_frames_and_state_every_time() {
  let session: Vec<Vec<GameControl>> = (0..1_000_u64)
    .map(|tick| match tick % 250 {
      0 => vec![input(
        tick * 10,
        MovementInputKind::Action {
          action: MovementAction::Forward,
          is_pressed: true,
        },
      )],
      100 => vec![GameControl::Face(MovementHeading {
        yaw: tick as f32 * 0.001,
        pitch: -0.04,
      })],
      200 => vec![input(
        tick * 10,
        MovementInputKind::Action {
          action: MovementAction::Accel,
          is_pressed: tick % 500 == 200,
        },
      )],
      _ => Vec::new(),
    })
    .collect();
  let replay = || -> Replay {
    let mut stepper: LoopStepper<GameState> = stepper();
    let frames: Vec<LoopFrame<GameFrame>> = session
      .iter()
      .map(|commands| {
        stepper
          .step(commands.iter().cloned().map(player_control))
          .expect("a step");
        stepper.get_frame()
      })
      .collect();

    Replay {
      frames,
      world: stepper.get_state().world.clone(),
      progress: stepper.get_state().progress.clone(),
    }
  };
  let first: Replay = replay();
  let second: Replay = replay();
  let first_frames: &[LoopFrame<GameFrame>] = &first.frames;

  assert_eq!(first.frames, second.frames);
  assert!(first.world == second.world);
  assert!(first.progress == second.progress);
  assert!(
    first_frames
      .iter()
      .any(|frame| frame.state.poses.len() != first_frames[0].state.poses.len())
  );
}

struct Seen {
  tick: u64,
  graph_level: Option<LevelId>,
  camera: MovementCamera,
  objects: usize,
  elapsed: u64,
}

fn read(game_loop: &GameLoop<GameState>) -> Seen {
  game_loop
    .snapshot(|stepper| {
      let state: &GameState = stepper.get_state();

      Seen {
        tick: stepper.get_time().tick,
        graph_level: state.level.graph_level,
        camera: *state.get_player_body().expect("the player's body").get_camera(),
        objects: state.world.objects.get_records().len(),
        elapsed: state.progress.time.get_elapsed(),
      }
    })
    .recv_timeout(WAIT)
    .expect("the loop answers a snapshot")
}

fn read_until(game_loop: &GameLoop<GameState>, done: impl Fn(&Seen) -> bool) -> Seen {
  let deadline: Instant = Instant::now() + WAIT;

  loop {
    let seen: Seen = read(game_loop);

    if done(&seen) {
      return seen;
    }

    assert!(Instant::now() < deadline, "the loop never reached what was waited for");
    std::thread::sleep(Duration::from_millis(5));
  }
}

#[test]
fn replaces_the_level_under_a_running_loop_keeping_the_game() {
  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);
  let game_loop: GameLoop<GameState> = GameLoop::start(
    LoopStepper::new(clock.get_step(), travel_state()),
    clock,
    LoopSession::default(),
  )
  .expect("the loop starts");
  let before: Seen = read_until(&game_loop, |seen| seen.tick > 5);

  // The next level is built beside the running loop, as on the pool.
  assert!(
    game_loop
      .send(world_command(GameWorldCommand::ReplaceLevel(Box::new(next_level(
        Some(*NEXT_LEVEL),
        None
      )))))
      .is_ok()
  );

  let after: Seen = read_until(&game_loop, |seen| seen.graph_level == Some(*NEXT_LEVEL));

  // The level and the player's place are new; the game and its time go on.
  assert_eq!(
    (after.camera.position.x, after.camera.position.z),
    (ARRIVAL.x, ARRIVAL.z)
  );
  assert_eq!(after.objects, before.objects);
  assert!(after.tick > before.tick);
  assert!(after.elapsed > before.elapsed);

  let later: Seen = read_until(&game_loop, |seen| seen.tick > after.tick + 5);

  assert_eq!(later.graph_level, Some(*NEXT_LEVEL));
}

#[test]
fn arrives_on_the_vertex_the_graph_finds_teleported_once_facing_ahead_and_counted() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), travel_state());
  // Facing away, so the arrival has to turn the player.
  let away: MovementHeading = MovementHeading {
    yaw: std::f32::consts::PI,
    pitch: 0.3,
  };

  stepper.step([player_control(GameControl::Face(away))]).expect("a step");
  assert_eq!(stepper.get_state().get_player_heading(), away);

  let before: LoopFrame<GameFrame> = stepper.get_frame();

  stepper
    .step([world_command(GameWorldCommand::ReplaceLevel(Box::new(next_level(
      Some(*NEXT_LEVEL),
      None,
    ))))])
    .expect("a step");

  let entered: LoopFrame<GameFrame> = stepper.get_frame();
  let state: &GameState = stepper.get_state();
  let objects: &ObjectRegistry = &state.world.objects;
  let place: ObjectPlace = objects.get_place(player_id()).expect("a place");

  // On the arrival vertex's level point, with zero angles.
  assert_eq!(
    (place.level, place.game_vertex),
    (Some(*NEXT_LEVEL), Some(GraphVertexId::of_index(1)))
  );
  assert_eq!(place.direction, Vec3::ZERO);
  assert!(holds_player(objects, *NEXT_LEVEL));
  assert!(!holds_player(objects, *LEVEL));
  // A presented game turns its control rotation to this heading (`GameServerEntered::heading`).
  assert_eq!(state.get_player_heading(), GameState::ARRIVAL_HEADING);
  assert_eq!(entered.state.camera.get_heading(), GameState::ARRIVAL_HEADING);
  assert_eq!(
    (entered.state.camera.position.x, entered.state.camera.position.z),
    (ARRIVAL.x, ARRIVAL.z)
  );

  // One more teleport, a cut, and one more level entered.
  assert_eq!(entered.state.teleports.count, before.state.teleports.count + 1);
  assert_eq!(GameFrame::find_teleport(&before, &entered), Some(TeleportKind::Cut));
  assert_eq!(
    (entered.state.level_entered, entered.state.graph_level),
    (before.state.level_entered + 1, Some(*NEXT_LEVEL))
  );
}

#[test]
fn takes_the_left_level_offline_and_the_entered_one_online_in_the_step_that_enters() {
  let mut game: GameState = travel_state();
  let objects: &mut ObjectRegistry = &mut game.world.objects;
  let mut place = |name: &str, switching: ObjectSwitching, position: Vec3, level: LevelId| {
    objects
      .create(
        ObjectRecord {
          switching,
          ..record(String::from(name), "stalker", position)
        },
        Some(level),
      )
      .expect("a free slot")
  };
  // Distance never takes the first offline, and it is on the old level.
  let window: ObjectId = place("window", ObjectSwitching::AlwaysOnline, Vec3::ZERO, *LEVEL);
  let carried: ObjectId = place("carried", ObjectSwitching::ByDistance, Vec3::ZERO, *LEVEL);
  let near_arrival: ObjectId = place("near_arrival", ObjectSwitching::ByDistance, ARRIVAL, *NEXT_LEVEL);

  objects.transfer(carried, Some(player_id()), 0);

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), game);
  let list_online = |stepper: &LoopStepper<GameState>| -> Vec<ObjectId> {
    stepper
      .get_state()
      .world
      .objects
      .get_online()
      .iter()
      .map(|(id, _)| id)
      .collect()
  };

  stepper.step([]).expect("a step");

  let before: Vec<ObjectId> = list_online(&stepper);

  assert!(before.contains(&window) && before.contains(&ObjectId::of_index(0)));
  assert!(!before.contains(&near_arrival));

  // Entered well before A-Life's next update is due.
  stepper
    .step([world_command(GameWorldCommand::ReplaceLevel(Box::new(next_level(
      Some(*NEXT_LEVEL),
      None,
    ))))])
    .expect("a step");

  assert_eq!(list_online(&stepper), [player_id(), carried, near_arrival]);
}

#[test]
fn places_the_objects_of_the_level_entered_and_releases_those_of_the_one_left() {
  let definitions: GameDefinitions = read_definitions("[entity.stairs]\n");
  let ladder = |level: &str, name: &str| {
    let text: String = format!(
      "[placement.{level}.{name}]\nentity = stairs\nposition = 0, 0, 0\nladder.size = 1, 4, 0.5\nswitching = \
       always_online\n"
    );
    let (contents, issues): (LevelContents, Vec<String>) = read_level_contents(&text, level, &definitions);

    assert!(issues.is_empty(), "{issues:?}");

    contents
  };
  let enter = |level: LevelId, contents: LevelContents| {
    let mut entry: GameLevelEntry = next_level(Some(level), None);

    entry.level.contents = contents;
    world_command(GameWorldCommand::ReplaceLevel(Box::new(entry)))
  };
  let find = |stepper: &LoopStepper<GameState>, key: &str| {
    let objects: &ObjectRegistry = &stepper.get_state().world.objects;
    let id: Option<ObjectId> = objects.find_by_placement(key);

    id.map(|id| (id, objects.is_online(id)))
  };
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), travel_state());
  let count = |stepper: &LoopStepper<GameState>| stepper.get_state().world.objects.get_records().len();
  let before: usize = count(&stepper);

  stepper
    .step([enter(*NEXT_LEVEL, ladder("hilltop", "stairs"))])
    .expect("a step");

  let (stairs, is_online): (ObjectId, bool) = find(&stepper, "hilltop.stairs").expect("placed");

  assert!(is_online, "in the step that enters");
  assert_eq!(count(&stepper), before + 1);

  stepper.step([enter(*LEVEL, ladder("shore", "steps"))]).expect("a step");

  assert_eq!(find(&stepper, "hilltop.stairs"), None);
  assert!(find(&stepper, "shore.steps").is_some());
  assert_eq!(count(&stepper), before + 1);

  stepper
    .step([enter(*NEXT_LEVEL, ladder("hilltop", "stairs"))])
    .expect("a step");

  let (again, _): (ObjectId, bool) = find(&stepper, "hilltop.stairs").expect("placed again");

  assert_ne!(
    again, stairs,
    "a new object, so nothing kept of the old one is taken for its"
  );
}

#[test]
fn shows_the_light_of_a_placed_object_whether_of_the_level_or_of_the_world() {
  let definitions: GameDefinitions = read_definitions("[entity.barrel]\n");
  let lamp = |level: &str, range: f32| {
    format!(
      "[placement.{level}.lamp]\nentity = barrel\nposition = 0, 0, 0\nlight.range = {range}\nswitching = \
       always_online\n"
    )
  };
  let mut state: GameState = travel_state();
  let everywhere: GameDefinitions = read_definitions(&format!("[entity.barrel]\n{}", lamp("shore", 3.0)));

  static_data_mut(&mut state).lights = Arc::new(everywhere.placements.create_lights());

  let world_wide: ObjectId = state
    .world
    .objects
    .create(
      ObjectRecord {
        placement: Some(PlacementKey::new(Some("shore"), "lamp").expect("a key")),
        ..record(String::from("lamp"), "barrel", Vec3::ZERO)
      },
      Some(*LEVEL),
    )
    .expect("a free id");

  state.world.objects.bring_online(world_wide, 0);

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), state);
  let list_ranges = |stepper: &LoopStepper<GameState>| -> Vec<f32> {
    stepper
      .get_state()
      .get_frame()
      .poses
      .iter()
      .filter_map(|pose| Some(pose.light.as_ref()?.range))
      .collect()
  };

  assert_eq!(list_ranges(&stepper), [3.0]);

  let (contents, issues): (LevelContents, Vec<String>) =
    read_level_contents(&lamp("hilltop", 5.0), "hilltop", &definitions);
  let mut entry: GameLevelEntry = next_level(Some(*NEXT_LEVEL), None);

  assert!(issues.is_empty(), "{issues:?}");

  entry.level.contents = contents;
  stepper
    .step([world_command(GameWorldCommand::ReplaceLevel(Box::new(entry)))])
    .expect("a step");

  assert_eq!(list_ranges(&stepper), [5.0], "the other left behind, offline");
}

#[test]
fn takes_the_custom_data_of_the_level_entered() {
  let text: &str = "[placement.hilltop.stairs]\nentity = stairs\nposition = 0, 0, 0\nladder.size = 1, 4, 0.5\n\
     custom_data = \"[logic]\"\n";
  let key: PlacementKey = PlacementKey::new(Some("hilltop"), "stairs").expect("a key");
  let mut game: GameState = travel_state();
  let mut entry: GameLevelEntry = next_level(Some(*NEXT_LEVEL), None);

  entry.level.contents = read_level_contents(text, "hilltop", &GameDefinitions::default()).0;
  assert!(game.caches.custom_data_mut().get_placed(&key).is_none());

  game
    .apply(world_command(GameWorldCommand::ReplaceLevel(Box::new(entry))))
    .expect("taken");

  assert!(game.caches.custom_data_mut().get_placed(&key).is_some());
}

// Only objects with a visual and no holder that are near the arrival or always online are listed; a walking creature is
// animated.
#[test]
fn reads_the_objects_that_come_online_where_a_jump_arrives() {
  let mut game: GameState = travel_state();

  static_data_mut(&mut game).animation = AnimationConfig {
    gaits: Arc::new(CreatureGaits::new(BTreeMap::from([(
      EntityName::new("stalker"),
      CreatureGait {
        kind: CreatureKind::Stalker,
        walk_speed: 1.1,
        run_speed: 3.0,
      },
    )]))),
    deaths: Arc::default(),
  };

  let objects: &mut ObjectRegistry = &mut game.world.objects;
  let mut place = |name: &str, position: Vec3, level: LevelId, visual: Option<&str>| {
    let entity: &str = if name == "box" { "inventory_box" } else { "stalker" };
    let id: ObjectId = objects
      .create(record(String::from(name), entity, position), Some(level))
      .expect("a free slot");

    if name != "box" {
      objects.set_creature(id, ObjectCreature { health: 1.0 });
    }

    if let Some(visual) = visual {
      assert!(objects.set_visual(id, ObjectVisual::of_name(visual).expect("a visual")));
    }

    id
  };
  let near: ObjectId = place("near", ARRIVAL, *NEXT_LEVEL, Some("actors\\stalker"));
  let held: ObjectId = place("held", ARRIVAL, *NEXT_LEVEL, Some("weapons\\ak74"));

  place("box", ARRIVAL, *NEXT_LEVEL, Some("equipments\\box"));
  place(
    "far",
    ARRIVAL + Vec3::new(500.0, 0.0, 0.0),
    *NEXT_LEVEL,
    Some("actors\\stalker"),
  );
  place("unseen", ARRIVAL, *NEXT_LEVEL, None);
  place("left", ARRIVAL, *LEVEL, Some("actors\\stalker"));
  objects.transfer(held, Some(near), 0);

  let (contents, issues) = read_level_contents(
    &format!(
      "[placement.hilltop.barrel]\nentity = barrel\nposition = {}, {}, {}\nvisual = barrel\n\n\
       [placement.hilltop.far_barrel]\nentity = barrel\nposition = {far}, 0, 0\nvisual = far_barrel\n\n\
       [placement.hilltop.far_door]\nentity = barrel\nposition = {far}, 0, 0\nvisual = door\n\
       switching = always_online\n\n\
       [placement.hilltop.hidden]\nentity = barrel\nposition = {}, {}, {}\nvisual = hidden\n\
       switching = always_offline\n\n\
       [placement.hilltop.lamp]\nentity = barrel\nposition = {}, {}, {}\nlight.range = 7\n\n\
       [placement.hilltop.place]\nentity = barrel\nposition = 0, 0, 0\n",
      ARRIVAL.x,
      ARRIVAL.y,
      ARRIVAL.z,
      ARRIVAL.x,
      ARRIVAL.y,
      ARRIVAL.z,
      ARRIVAL.x,
      ARRIVAL.y,
      ARRIVAL.z,
      far = ARRIVAL.x + 500.0
    ),
    "hilltop",
    &read_definitions("[entity.barrel]\n"),
  );
  let lamp: Arc<ObjectLight> = Arc::clone(
    contents
      .lights
      .find(&PlacementKey::new(Some("hilltop"), "lamp").expect("a key"))
      .expect("the lamp's light"),
  );
  let arrival: GameArrivalModel = GameArrivalModelRead {
    level: String::from("hilltop"),
    placements: contents.placements,
  }
  .build(&game);

  assert!(issues.is_empty(), "{issues:?}");

  assert_eq!(
    arrival.objects,
    [
      GameArrivalObject {
        visual: Some(Arc::from("actors\\stalker")),
        light: None,
        creature_type: Some(CreatureType::Stalker),
        is_animated: true,
      },
      GameArrivalObject {
        visual: Some(Arc::from("equipments\\box")),
        light: None,
        creature_type: None,
        is_animated: false,
      },
      GameArrivalObject {
        visual: Some(Arc::from("barrel")),
        light: None,
        creature_type: None,
        is_animated: false,
      },
      GameArrivalObject {
        visual: Some(Arc::from("door")),
        light: None,
        creature_type: None,
        is_animated: false,
      },
      GameArrivalObject {
        visual: None,
        light: Some(lamp),
        creature_type: None,
        is_animated: false,
      },
    ]
  );
  assert_eq!(
    GameArrivalModelRead {
      level: String::from("nowhere"),
      placements: Arc::default(),
    }
    .build(&game),
    GameArrivalModel::default()
  );
}

#[test]
fn refuses_to_move_a_player_without_a_body() {
  let mut state: GameState = walking_state();
  let camera: MovementCamera = MovementCamera::looking_at(Vec3::X, Vec3::X + Vec3::Z);

  state.world.stores.character_bodies = Store::default();

  for command in [GameWorldCommand::Pose(camera), GameWorldCommand::Noclip] {
    assert_eq!(
      state.apply(world_command(command)),
      Err(GameError::Movement(MovementError::NoBody {
        mover: state.world.player
      }))
    );
  }
}

/// The walker stays where it is.
#[test]
fn refuses_a_pose_outside_the_physics_world_and_steps_on() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(walking_state);

  stepper.step([]);

  let before: LoopFrame<GameFrame> = stepper.get_frame();
  let eye: f32 = WalkMode::default().get_eye_height(WalkStance::Standing);
  let far: MovementCamera = MovementCamera::looking_at(Vec3::new(6000.0, eye, 0.0), Vec3::new(6000.0, eye, 1.0));

  assert_eq!(
    stepper.step_refused(world_command(GameWorldCommand::Pose(far))),
    GameError::Movement(MovementError::OutsidePhysics {
      feet: Vec3::new(6000.0, 0.0, 0.0),
    })
  );
  stepper.run([], 10);

  let after: LoopFrame<GameFrame> = stepper.get_frame();

  assert_eq!(after.state.teleports, before.state.teleports, "posed nowhere");
  assert!(
    stepper
      .get_state()
      .get_player_body()
      .is_some_and(|body| body.get_feet().x.abs() < 1.0 && body.get_walk().character.is_held()),
    "still walking at the origin"
  );
}

#[test]
fn refuses_a_level_the_graph_leads_to_no_vertex_of_keeping_the_level_played() {
  let refusal = |mut state: GameState, entered: Option<LevelId>| {
    let Err(error) = state.apply(world_command(GameWorldCommand::ReplaceLevel(Box::new(next_level(
      entered, None,
    ))))) else {
      panic!("the level change was taken");
    };

    assert_eq!(state.level.graph_level, Some(*LEVEL), "the level played is kept");
    assert_eq!(state.level.entered, 0);

    error
  };

  assert_eq!(
    refusal(travel_state(), None),
    GameError::Level(GameLevelError::LevelOffGraph {
      level: String::from("hilltop")
    })
  );
  assert_eq!(
    refusal(travel_state(), Some(*SPAWN_LEVEL)),
    GameError::Level(GameLevelError::ArrivalNotFound {
      level: String::from("hilltop")
    })
  );
  // No vertex where the player stands, or none on the played level.
  assert_eq!(
    refusal(state(), Some(*NEXT_LEVEL)),
    GameError::Level(GameLevelError::PlayerOffGraph)
  );
}

#[test]
fn replaces_the_navigation_mesh_with_the_level() {
  let mut game: GameState = travel_state();

  game.level.navigation_mesh = Some(ground_mesh(0.0));

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), game);
  let enter = |navigation_mesh: Option<Arc<NavigationMesh>>| {
    world_command(GameWorldCommand::ReplaceLevel(Box::new(next_level(
      Some(*NEXT_LEVEL),
      navigation_mesh,
    ))))
  };

  stepper.step([enter(Some(ground_mesh(0.5)))]).expect("a step");

  assert_eq!(stepper.get_state().level.navigation_mesh, Some(ground_mesh(0.5)));

  stepper.step([enter(None)]).expect("a step");

  assert_eq!(
    stepper.get_state().level.navigation_mesh,
    None,
    "a level without a map keeps none"
  );
  assert_eq!(
    stepper.get_state().level.entered,
    2,
    "the same level entered again counts"
  );
}

#[test]
fn stands_the_player_on_no_level_where_the_graph_holds_none_and_the_switch_rests() {
  let mut game: GameState = state();

  game.level.graph_level = None;
  assert!(place_player_record(&mut game));

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), game);

  stepper.step([]).expect("a step");

  let state: &GameState = stepper.get_state();
  let objects: &ObjectRegistry = &state.world.objects;

  assert_eq!(objects.get_level(player_id()), None);
  assert!(!holds_player(objects, *LEVEL) && !holds_player(objects, *SPAWN_LEVEL));
  assert_eq!(state.world.stores.alife.last_switch.tick, None, "the switch rests");
  assert!(objects.get_online().is_empty());
}
