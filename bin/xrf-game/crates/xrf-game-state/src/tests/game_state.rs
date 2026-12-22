use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_collections::BTreeMap;
use xrf_game_animation::{AnimationConfig, CreatureGait, CreatureGaits};
use xrf_game_contract::{MovementAction, MovementHeading, MovementInputKind};
use xrf_game_loop::{
  GameLoop, LoopClock, LoopFrame, LoopModelRead, LoopOutcome, LoopSession, LoopSpans, LoopState, LoopStepper,
};
use xrf_game_movement::{MovementCamera, MovementError, MovementInput, WalkMode, WalkStance};
use xrf_game_navigation::NavigationGrid;
use xrf_game_objects::{
  ObjectId, ObjectPlace, ObjectRecord, ObjectRegistry, ObjectSwitching, ObjectTeleports, ObjectVisual, TeleportCause,
  TeleportKind,
};
use xrf_game_world::GameWorld;
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::fixtures::fixture_states::{
  ARRIVAL, ARRIVAL_NODE, LEVEL, NEXT_LEVEL, SPAWN_LEVEL, assert_near, holds_player, latest_frame, navigation_grid,
  next_level, player_control, player_id, press, record, state, static_data_mut, stepper, travel_state, walking_state,
};
use crate::model::arrival::game_arrival_model::GameArrivalModel;
use crate::model::arrival::game_arrival_model_read::GameArrivalModelRead;
use crate::model::arrival::game_arrival_object::GameArrivalObject;
use crate::state::game_command::GameCommand;
use crate::state::game_control::GameControl;
use crate::state::game_error::GameError;
use crate::state::game_frame::GameFrame;
use crate::state::game_progress::GameProgress;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;
use crate::state::game_world_command::GameWorldCommand;
use crate::state::level::game_level_error::GameLevelError;
use crate::time::game_time_command::GameTimeCommand;

/// Upper bound for every wait, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(10);

/// End state of a recorded session replay.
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
      GameCommand::World(GameWorldCommand::Pose(MovementCamera::looking_at(near, near + Vec3::Z))),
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
    .step([GameCommand::World(GameWorldCommand::Pose(MovementCamera::looking_at(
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

  // A load put in place is a cut, whatever it loaded.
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

  // Teleported once at the start, then flown, never stood: moved, so counted nowhere.
  assert_eq!(stepper.get_state().world.objects.get_teleports(player_id()).count, 1);

  stepper
    .step([GameCommand::World(GameWorldCommand::Pose(camera))])
    .expect("a step");

  let frame: LoopFrame<GameFrame> = stepper.get_frame();
  let objects: &ObjectRegistry = &stepper.get_state().world.objects;

  assert_eq!(objects.get_teleports(player_id()).count, 2);
  assert_eq!(frame.state.teleports.count, 2);
  // Stood there and flown on a step, forward still held: the player's record went with the camera.
  assert!(objects.get_place(player_id()).is_some_and(|place| {
    place.position.abs_diff_eq(frame.state.feet, 1e-5) && place.position.distance(camera.position) < 0.2
  }));

  // An online object teleported by another hand is posed with its count, the rest but the player with none.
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

  // Posed 70 m off, a cut; the player online beside it carries its own from the start's teleport, a level start.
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
  assert!(!objects.get_level_objects(LEVEL).any(|id| id == released));
}

#[test]
fn hands_on_what_was_done_to_objects_before_a_command_and_in_each_step() {
  let mut state: GameState = state();

  state.world.objects.bring_online(ObjectId::of_index(2), 0);
  assert!(!state.world.objects.get_lifecycle().is_empty());

  // The state hands on what is pending whenever the loop asks it.
  state.apply_deferred();
  assert!(state.world.objects.get_lifecycle().is_empty());

  // A change before a command is handed on with it, and A-Life's switch after its step.
  state.world.objects.bring_online(ObjectId::of_index(3), 0);

  let online: usize = state.world.objects.get_online().len();
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), state);

  stepper
    .step([GameCommand::World(GameWorldCommand::Time(GameTimeCommand::SetFactor {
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
    .step([GameCommand::World(GameWorldCommand::Pose(camera))])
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

  // A simulated second at ten game seconds a second.
  assert_eq!(stepper.get_state().progress.time.get_elapsed(), 10_000);
  assert!((stepper.get_frame().state.time_of_day - start - 10.0).abs() < 1e-3);
}

/// The test frame of `tick` at `time_of_day` seconds, `elapsed` game milliseconds into the game.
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

  // Within 135 m of the origin: the objects at 0 to 120 m, and the player, posed in id order.
  let poses: Vec<u32> = stepper
    .get_frame()
    .state
    .poses
    .iter()
    .map(|pose| pose.id.get_index())
    .collect();

  assert_eq!(poses, vec![0, 1, 2, 3, 4, 5, 6, 50]);

  // Fly forward at 10 m/s for 30 s; A-Life sweeps every 265 ms on the way.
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

  // About 300 m along: those within 135 m are online, those beyond 165 m behind are not.
  assert!((camera_z - 300.0).abs() < 1.0, "{camera_z}");
  assert!(online.contains(&15) && online.contains(&21));
  assert!(!online.contains(&0) && !online.contains(&6));
  // 160 m behind is between the two distances: it went online on the way and stays so.
  assert!(online.contains(&7));
  // The player's record went with it: in flight, where the camera is.
  assert_near(player.position, stepper.get_frame().state.camera.position);
}

/// Replay tripwire: a recorded session of flying and looking over a field steps the whole state to the same frames,
/// objects and movement every time. Wall clock reads, hash map order or unseeded randomness break it; physics is
/// compared through what it moves.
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

/// State the tests read from the running loop between two ticks.
struct Seen {
  tick: u64,
  graph_level: Option<u8>,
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

/// Reads the running loop until `done` holds for the read.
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

  // The next level, built beside the running loop as the pool builds one.
  assert!(
    game_loop
      .send(GameCommand::World(GameWorldCommand::ReplaceLevel(Box::new(
        next_level(Some(NEXT_LEVEL), None)
      ))))
      .is_ok()
  );

  let after: Seen = read_until(&game_loop, |seen| seen.graph_level == Some(NEXT_LEVEL));

  // The level and where the player stands are the new level's; the game and its time went on.
  assert_eq!(
    (after.camera.position.x, after.camera.position.z),
    (ARRIVAL.x, ARRIVAL.z)
  );
  assert_eq!(after.objects, before.objects);
  assert!(after.tick > before.tick);
  assert!(after.elapsed > before.elapsed);

  // The loop steps on over the new level.
  let later: Seen = read_until(&game_loop, |seen| seen.tick > after.tick + 5);

  assert_eq!(later.graph_level, Some(NEXT_LEVEL));
}

#[test]
fn arrives_on_the_vertex_the_graph_finds_teleported_once_facing_ahead_and_counted() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), travel_state());
  // Facing away, so the arrival has to turn the player rather than leave it facing as it stood.
  let away: MovementHeading = MovementHeading {
    yaw: std::f32::consts::PI,
    pitch: 0.3,
  };

  stepper.step([player_control(GameControl::Face(away))]).expect("a step");
  assert_eq!(stepper.get_state().get_player_heading(), away);

  let before: LoopFrame<GameFrame> = stepper.get_frame();

  stepper
    .step([GameCommand::World(GameWorldCommand::ReplaceLevel(Box::new(
      next_level(Some(NEXT_LEVEL), None),
    )))])
    .expect("a step");

  let entered: LoopFrame<GameFrame> = stepper.get_frame();
  let state: &GameState = stepper.get_state();
  let objects: &ObjectRegistry = &state.world.objects;
  let place: ObjectPlace = objects.get_place(player_id()).expect("a place");

  // On the arrival vertex's level point, game and level vertices, angles zero.
  assert_eq!(
    (place.level, place.game_vertex, place.level_vertex),
    (Some(NEXT_LEVEL), Some(1), Some(ARRIVAL_NODE))
  );
  assert_eq!(place.direction, Vec3::ZERO);
  assert!(holds_player(objects, NEXT_LEVEL));
  assert!(!holds_player(objects, LEVEL));
  // The heading a run showing the game turns its control rotation to (`GameServerEntered::heading`), in the state and
  // in the camera it publishes.
  assert_eq!(state.get_player_heading(), GameState::ARRIVAL_HEADING);
  assert_eq!(entered.state.camera.get_heading(), GameState::ARRIVAL_HEADING);
  assert_eq!(
    (entered.state.camera.position.x, entered.state.camera.position.z),
    (ARRIVAL.x, ARRIVAL.z)
  );

  // Told apart from the level left: teleported once, a cut, one level more entered.
  assert_eq!(entered.state.teleports.count, before.state.teleports.count + 1);
  assert_eq!(GameFrame::find_teleport(&before, &entered), Some(TeleportKind::Cut));
  assert_eq!(
    (entered.state.level_entered, entered.state.graph_level),
    (before.state.level_entered + 1, Some(NEXT_LEVEL))
  );
}

#[test]
fn takes_the_left_level_offline_and_the_entered_one_online_in_the_step_that_enters() {
  let mut game: GameState = travel_state();
  let objects: &mut ObjectRegistry = &mut game.world.objects;
  let mut place = |name: &str, switching: ObjectSwitching, position: Vec3, level: u8| {
    objects
      .create(
        ObjectRecord {
          switching,
          ..record(String::from(name), ClsId::AiStlS, position, 0)
        },
        Some(level),
      )
      .expect("a free slot")
  };
  // Distance never takes the first offline, and it stands on the level left.
  let window: ObjectId = place("window", ObjectSwitching::AlwaysOnline, Vec3::ZERO, LEVEL);
  let carried: ObjectId = place("carried", ObjectSwitching::ByDistance, Vec3::ZERO, LEVEL);
  let near_arrival: ObjectId = place("near_arrival", ObjectSwitching::ByDistance, ARRIVAL, NEXT_LEVEL);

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

  // Entered well before A-Life's next update was due.
  stepper
    .step([GameCommand::World(GameWorldCommand::ReplaceLevel(Box::new(
      next_level(Some(NEXT_LEVEL), None),
    )))])
    .expect("a step");

  assert_eq!(list_online(&stepper), [player_id(), carried, near_arrival]);
}

// The arrival read lists what comes online where a jump to the next level arrives: near it, wearing a visual and held
// by none, a creature that walks animated.
#[test]
fn reads_the_objects_that_come_online_where_a_jump_arrives() {
  let mut game: GameState = travel_state();

  static_data_mut(&mut game).animation = AnimationConfig {
    gaits: Arc::new(CreatureGaits::new(BTreeMap::from([(
      String::from("stalker"),
      CreatureGait {
        walk_speed: 1.1,
        run_speed: 3.0,
      },
    )]))),
    deaths: Arc::default(),
  };

  let objects: &mut ObjectRegistry = &mut game.world.objects;
  let mut place = |name: &str, position: Vec3, level: u8, visual: Option<&str>| {
    let class: ClsId = if name == "box" { ClsId::SInvBox } else { ClsId::AiStlS };
    let id: ObjectId = objects
      .create(record(String::from(name), class, position, 0), Some(level))
      .expect("a free slot");

    if let Some(visual) = visual {
      assert!(objects.set_visual(id, ObjectVisual::of_name(visual).expect("a visual")));
    }

    id
  };
  let near: ObjectId = place("near", ARRIVAL, NEXT_LEVEL, Some("actors\\stalker"));
  let held: ObjectId = place("held", ARRIVAL, NEXT_LEVEL, Some("weapons\\ak74"));
  let still: ObjectId = place("box", ARRIVAL, NEXT_LEVEL, Some("equipments\\box"));

  place(
    "far",
    ARRIVAL + Vec3::new(500.0, 0.0, 0.0),
    NEXT_LEVEL,
    Some("actors\\stalker"),
  );
  place("unseen", ARRIVAL, NEXT_LEVEL, None);
  place("left", ARRIVAL, LEVEL, Some("actors\\stalker"));
  objects.transfer(held, Some(near), 0);

  let arrival: GameArrivalModel = GameArrivalModelRead {
    level: String::from("hilltop"),
  }
  .build(&game);

  assert_eq!(
    arrival.objects,
    [
      GameArrivalObject {
        id: near,
        visual: Arc::from("actors\\stalker"),
        class: ClsId::AiStlS,
        is_animated: true,
      },
      GameArrivalObject {
        id: still,
        visual: Arc::from("equipments\\box"),
        class: ClsId::SInvBox,
        is_animated: false,
      },
    ]
  );
  assert_eq!(
    GameArrivalModelRead {
      level: String::from("nowhere"),
    }
    .build(&game),
    GameArrivalModel::default()
  );
}

/// A pose standing the walker past the physics world's frame is refused, the walker left where it walks, and the
/// game steps on.
#[test]
fn refuses_a_pose_outside_the_physics_world_and_steps_on() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), walking_state());

  stepper.step([]).expect("a step");

  let before: LoopFrame<GameFrame> = stepper.get_frame();
  let eye: f32 = WalkMode::default().get_eye_height(WalkStance::Standing);
  let far: MovementCamera = MovementCamera::looking_at(Vec3::new(6000.0, eye, 0.0), Vec3::new(6000.0, eye, 1.0));
  let mut outcomes: Vec<LoopOutcome<GameError>> = Vec::new();

  stepper
    .step_answered(
      [GameCommand::World(GameWorldCommand::Pose(far))],
      LoopSpans::untimed(),
      |outcome| outcomes.push(outcome),
    )
    .expect("a step");

  assert_eq!(
    outcomes,
    [LoopOutcome::Refused(GameError::Movement(
      MovementError::OutsidePhysics {
        feet: Vec3::new(6000.0, 0.0, 0.0),
      }
    ))]
  );

  for _ in 0..10 {
    stepper.step([]).expect("a step");
  }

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
  let refusal = |mut state: GameState, entered: Option<u8>| {
    let LoopOutcome::Refused(error) = state.apply(GameCommand::World(GameWorldCommand::ReplaceLevel(Box::new(
      next_level(entered, None),
    )))) else {
      panic!("the level change was taken");
    };

    assert_eq!(state.level.graph_level, Some(LEVEL), "the level played is kept");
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
    refusal(travel_state(), Some(NEXT_LEVEL + 1)),
    GameError::Level(GameLevelError::ArrivalNotFound {
      level: String::from("hilltop")
    })
  );
  // A graph holding no vertex the player stands on, nor one on the played level.
  assert_eq!(
    refusal(state(), Some(NEXT_LEVEL)),
    GameError::Level(GameLevelError::PlayerOffGraph)
  );
}

#[test]
fn replaces_the_navigation_grid_with_the_level() {
  let mut game: GameState = travel_state();

  game.level.navigation_grid = Some(navigation_grid(0));

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), game);
  let enter = |navigation_grid: Option<NavigationGrid>| {
    GameCommand::World(GameWorldCommand::ReplaceLevel(Box::new(next_level(
      Some(NEXT_LEVEL),
      navigation_grid,
    ))))
  };

  stepper.step([enter(Some(navigation_grid(500)))]).expect("a step");

  assert_eq!(stepper.get_state().level.navigation_grid, Some(navigation_grid(500)));

  stepper.step([enter(None)]).expect("a step");

  assert_eq!(
    stepper.get_state().level.navigation_grid,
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
  assert!(game.teleport_player());

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), game);

  stepper.step([]).expect("a step");

  let state: &GameState = stepper.get_state();
  let objects: &ObjectRegistry = &state.world.objects;

  assert_eq!(objects.get_level(player_id()), None);
  assert!(!holds_player(objects, LEVEL) && !holds_player(objects, SPAWN_LEVEL));
  assert_eq!(state.world.stores.alife.last_switch.tick, None, "the switch rests");
  assert!(objects.get_online().is_empty());
}
