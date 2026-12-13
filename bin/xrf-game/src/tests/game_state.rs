use std::f32::consts::FRAC_PI_2;
use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_game_combat::ViewState;
use xrf_game_loop::{
  GameLoop, LoopClock, LoopFrame, LoopOutcome, LoopRead, LoopSession, LoopSnapshots, LoopSpans, LoopState, LoopStepper,
};
use xrf_game_movement::{
  MovementAction, MovementCamera, MovementCommand, MovementError, MovementHeading, MovementInput, MovementInputKind,
  MovementInputState, MovementMode, WalkMode, WalkStance,
};
use xrf_game_navigation::NavigationGrid;
use xrf_game_objects::{
  ObjectId, ObjectPlace, ObjectRecord, ObjectRegistry, ObjectTeleports, TeleportCause, TeleportKind,
};
use xrf_game_settings::GameInputSettings;
use xrf_game_world::GameWorld;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::CameraJump;
use xrf_world::{WorldHostCamera, WorldHostView, WorldViewProvider};

use crate::input::game_control_rotation::GameControlRotation;
use crate::read::find::game_find_read::GameFindRead;
use crate::read::find::game_find_report::GameFindReport;
use crate::read::find::game_goto_read::GameGotoRead;
use crate::read::find::game_goto_report::GameGotoReport;
use crate::read::game_read::GameRead;
use crate::state::game_command::GameCommand;
use crate::state::game_error::GameError;
use crate::state::game_frame::GameFrame;
use crate::state::game_inventory_frame::GameInventoryFrame;
use crate::state::game_level_error::GameLevelError;
use crate::state::game_progress::GameProgress;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;
use crate::state::game_view_provider::GameViewProvider;
use crate::tests::fixtures::{
  ARRIVAL, ARRIVAL_NODE, LEVEL, NEXT_LEVEL, SPAWN_LEVEL, navigation_grid, next_level, player_id, state, travel_state,
  walking_state,
};
use crate::time::game_time_command::GameTimeCommand;
use crate::view::game_camera_manager::GameCameraManager;

/// Upper bound for every wait, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(10);

fn assert_near(actual: Vec3, expected: Vec3) {
  assert!(actual.abs_diff_eq(expected, 1e-4), "{actual} is not {expected}");
}

/// End state of a recorded session replay.
struct Replay {
  frames: Vec<LoopFrame<GameFrame>>,
  world: GameWorld<GameStores>,
  progress: GameProgress,
}

fn stepper() -> LoopStepper<GameState> {
  LoopStepper::new(Duration::from_millis(10), state())
}

fn input(milliseconds: u64, kind: MovementInputKind) -> MovementCommand {
  MovementCommand::Input(MovementInput {
    at: Duration::from_millis(milliseconds),
    kind,
  })
}

fn press_forward() -> GameCommand {
  GameCommand::Movement(input(
    0,
    MovementInputKind::Action {
      action: MovementAction::Forward,
      is_pressed: true,
    },
  ))
}

#[test]
fn declares_each_jump_of_the_player_in_its_frame_with_its_kind_and_none_for_a_move() {
  let mut stepper: LoopStepper<GameState> = stepper();

  stepper.step([]).expect("a step");

  let before: LoopFrame<GameFrame> = stepper.get_frame();
  let near: Vec3 = before.state.camera.position + Vec3::X;

  stepper
    .step([
      GameCommand::Movement(MovementCommand::SetCamera(MovementCamera::looking_at(
        near,
        near + Vec3::Z,
      ))),
      press_forward(),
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
    .step([GameCommand::Movement(MovementCommand::SetCamera(
      MovementCamera::looking_at(far, far + Vec3::Z),
    ))])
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

  stepper.step([press_forward()]).expect("a step");
  stepper.step([]).expect("a step");

  // Teleported once at the start, then flown, never stood: moved, so counted nowhere.
  assert_eq!(stepper.get_state().world.objects.get_teleports(player_id()).count, 1);

  stepper
    .step([GameCommand::Movement(MovementCommand::SetCamera(camera))])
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
    .step([GameCommand::Time(GameTimeCommand::SetFactor { factor: 2.0 })])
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
    .step([GameCommand::Movement(MovementCommand::SetCamera(camera))])
    .expect("a step");

  assert_eq!(stepper.get_frame().state.camera, camera);
  assert_eq!(
    *stepper.get_state().get_player_mover().expect("a mover").get_camera(),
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

#[test]
fn feeds_the_world_the_latest_tick_facing_the_look_through_its_lens_and_the_games_day() {
  let snapshots: Arc<LoopSnapshots<GameFrame>> = Arc::new(LoopSnapshots::default());
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
  let control_rotation: &GameControlRotation = camera_manager.get_control_rotation();
  let lens: WorldHostCamera = WorldHostCamera {
    field_of_view: 75.0,
    ..WorldHostCamera::default()
  };
  let view: GameViewProvider = GameViewProvider::new(Arc::clone(&snapshots), Arc::clone(&camera_manager), lens);
  let now: Instant = Instant::now();

  // Before the loop's first frame, the lens alone and the viewport's own clock.
  assert_eq!(
    view.read(now),
    WorldHostView {
      camera: lens,
      clock: None,
      pause: None,
      jump: None,
      cut: 0,
      fade: 0.0,
    }
  );

  let mut stepper: LoopStepper<GameState> = stepper();

  stepper
    .step([GameCommand::Movement(MovementCommand::SetCamera(
      MovementCamera::looking_at(Vec3::new(4.0, 5.0, 6.0), Vec3::new(5.0, 5.0, 6.0)),
    ))])
    .expect("a step");
  snapshots.publish(now, stepper.get_frame());
  // Presentation turned the control rotation a quarter since: the view faces it at once, before any tick took it.
  control_rotation.face(MovementHeading {
    yaw: -FRAC_PI_2,
    pitch: 0.0,
  });

  let read: WorldHostView = view.read(now);

  assert_near(read.camera.position, Vec3::new(4.0, 5.0, 6.0));
  assert_near(read.camera.forward, -Vec3::X);
  assert_near(read.camera.up, Vec3::Y);
  assert_eq!(read.camera.field_of_view, 75.0);

  let clock = read.clock.expect("the game runs the day");

  assert!((clock.time - stepper.get_state().progress.time.get_time_of_day()).abs() < 1e-3);
  assert_eq!(clock.rate, 10.0);
  // The view's first frame is a cut, which the world hears in place of guessing it; the next, of the same tick, moved.
  assert_eq!(read.jump, Some(CameraJump::Cut));
  assert_eq!(view.read(now).jump, None);
  assert!(
    view.declares_jumps(),
    "the game declares every jump, so none is guessed"
  );
}

#[test]
fn draws_the_players_view_between_its_last_two_ticks_by_the_frames_instant() {
  let snapshots: Arc<LoopSnapshots<GameFrame>> = Arc::new(LoopSnapshots::default());
  let view: GameViewProvider = GameViewProvider::new(
    Arc::clone(&snapshots),
    Arc::new(GameCameraManager::default()),
    WorldHostCamera::default(),
  );
  let mut stepper: LoopStepper<GameState> = stepper();
  let at: Instant = Instant::now();
  let tick: Duration = Duration::from_millis(10);

  // Flying forward along `+z` at 10 m/s: 10 cm a tick.
  stepper.step([press_forward()]).expect("a step");
  snapshots.publish(at, stepper.get_frame());

  let previous: Vec3 = stepper.get_frame().state.camera.position;

  stepper.step([]).expect("a step");
  snapshots.publish(at + tick, stepper.get_frame());

  let latest: Vec3 = stepper.get_frame().state.camera.position;
  let read = |after: Duration| -> Vec3 {
    let read: LoopRead<GameFrame> = snapshots.read(at + tick + after).expect("a frame");

    view.get_camera(&read, at + tick + after).camera.position
  };

  assert_near(latest - previous, Vec3::new(0.0, 0.0, 0.1));
  // At the latest tick's instant, a tick behind it; 5 ms on, halfway between the two.
  assert_near(read(Duration::ZERO), previous);
  assert_near(read(Duration::from_millis(5)), previous + Vec3::new(0.0, 0.0, 0.05));
  // A stalled loop holds the view at the latest tick rather than guessing past it.
  assert_near(read(Duration::from_millis(10)), latest);
  assert_near(read(Duration::from_secs(1)), latest);
}

#[test]
fn runs_the_day_forward_across_midnight_between_frames() {
  let frame = |time_of_day: f32| GameFrame {
    camera: MovementCamera::default(),
    view: ViewState::default(),
    teleports: ObjectTeleports::default(),
    held: MovementInputState::default(),
    feet: Vec3::ZERO,
    mode: MovementMode::Fly,
    stance: WalkStance::Standing,
    lean: 0.0,
    control: 0.0,
    gait: None,
    ground: None,
    time_of_day,
    elapsed: 0,
    time_factor: 10.0,
    poses: Vec::new(),
    level_entered: 0,
    graph_level: None,
    player: ObjectId::of_index(0),
    active_item: None,
    weapon: None,
    condition: None,
    inventory: GameInventoryFrame::default(),
    searchable: Vec::new(),
    looked_at: None,
  };
  let time: f32 = frame(86_399.0).blend_time_of_day(&frame(1.0), 0.5);

  assert!(time.abs() < 1e-2, "{time} is not midnight");
}

#[test]
fn turns_the_look_as_the_mouse_moves_and_sends_it_once_a_change() {
  let control_rotation: GameControlRotation = GameControlRotation::default();
  let sensitivity: f32 = GameInputSettings::SENSITIVITY;
  let quarter: f32 = FRAC_PI_2 / sensitivity;

  // Moved right turns right: a quarter turn faces `+x`.
  control_rotation.turn(quarter, 0.0, sensitivity);
  assert!(
    control_rotation
      .get()
      .get_rotation()
      .mul_vec3(Vec3::Z)
      .abs_diff_eq(Vec3::X, 1e-4)
  );
  assert_eq!(control_rotation.take_changed(), Some(control_rotation.get()));
  assert_eq!(control_rotation.take_changed(), None);

  // Moved down looks down, held just short of straight down.
  control_rotation.turn(0.0, quarter * 3.0, sensitivity);
  assert!((control_rotation.get().pitch - MovementHeading::MOST_PITCH).abs() < 1e-4);

  // Facing where the simulation was stood sends nothing back.
  control_rotation.face(MovementHeading::default());
  assert_eq!(control_rotation.take_changed(), None);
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
  stepper.step([press_forward()]).expect("a step");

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
  let session: Vec<Vec<MovementCommand>> = (0..1_000_u64)
    .map(|tick| match tick % 250 {
      0 => vec![input(
        tick * 10,
        MovementInputKind::Action {
          action: MovementAction::Forward,
          is_pressed: true,
        },
      )],
      100 => vec![MovementCommand::Face(MovementHeading {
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
          .step(commands.iter().copied().map(GameCommand::Movement))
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
        camera: *state.get_player_mover().expect("a mover").get_camera(),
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
      .send(GameCommand::ReplaceLevel(Box::new(next_level(Some(NEXT_LEVEL), None))))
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

/// Returns whether the registry level index of `level` holds the player.
fn holds_player(objects: &ObjectRegistry, level: u8) -> bool {
  objects.get_level_objects(level).any(|id| id == player_id())
}

#[test]
fn stands_the_players_record_on_the_level_played_from_the_start_not_on_the_spawns() {
  let started: GameState = state();
  let place: ObjectPlace = started.world.objects.get_place(player_id()).expect("a place");

  // Where movement stands its feet, on the level played, teleported with no way between; on no vertex of a graph that
  // holds none, nor a node of a level without an AI map.
  assert_near(place.position, started.get_player_mover().expect("a mover").get_feet());
  assert_eq!(place.level, Some(LEVEL));
  assert_eq!((place.game_vertex, place.level_vertex), (None, None));
  assert_eq!(
    travel_state()
      .world
      .objects
      .get_place(player_id())
      .expect("a place")
      .game_vertex,
    Some(0),
    "the level's vertex nearest the feet"
  );
  assert!(holds_player(&started.world.objects, LEVEL));
  assert!(!holds_player(&started.world.objects, SPAWN_LEVEL));
  assert_eq!(started.world.objects.get_teleports(player_id()).count, 1);

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), started);

  stepper.step([press_forward()]).expect("a step");
  stepper.step([]).expect("a step");

  let objects: &ObjectRegistry = &stepper.get_state().world.objects;

  // Kept on the level played as it flies, moved there, never teleported again.
  assert_eq!(objects.get_level(player_id()), Some(LEVEL));
  assert!(holds_player(objects, LEVEL));
  assert_eq!(objects.get_teleports(player_id()).count, 1);

  // The actor's level is the level played: its own row and the field's stand on it, and `goto` shows an object there.
  let found: GameFindReport = GameFindRead {
    text: String::from("actor"),
    rows: GameFindRead::ROWS,
  }
  .read(&stepper);

  assert_eq!(found.actor_level, Some(LEVEL));
  assert!(found.rows.iter().all(|row| row.is_on_actor_level));
  assert!(found.rows.iter().any(|row| row.id == player_id()));

  let stalker: GameFindReport = GameFindRead {
    text: String::from("stalker_2"),
    rows: GameFindRead::ROWS,
  }
  .read(&stepper);

  assert!(stalker.rows[0].is_on_actor_level && stalker.rows[0].distance_m.is_some());

  let shown: GameGotoReport = GameGotoRead {
    id: ObjectId::of_index(2),
  }
  .read(&stepper);

  assert_eq!(shown.actor_level, Some(LEVEL));
  assert!(shown.find_shown().is_ok(), "{:?}", shown.find_shown());
}

#[test]
fn arrives_on_the_vertex_the_graph_finds_teleported_once_facing_ahead_and_counted() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), travel_state());

  stepper.step([]).expect("a step");

  let before: LoopFrame<GameFrame> = stepper.get_frame();

  stepper
    .step([GameCommand::ReplaceLevel(Box::new(next_level(Some(NEXT_LEVEL), None)))])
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
  assert_eq!(state.get_player_heading(), MovementHeading::default());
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
      [GameCommand::Movement(MovementCommand::SetCamera(far))],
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
      .get_player_mover()
      .is_some_and(|mover| mover.get_feet().x.abs() < 1.0 && mover.get_walk().character.is_held()),
    "still walking at the origin"
  );
}

#[test]
fn refuses_a_level_the_graph_leads_to_no_vertex_of_keeping_the_level_played() {
  let refusal = |mut state: GameState, entered: Option<u8>| {
    let LoopOutcome::Refused(error) = state.apply(GameCommand::ReplaceLevel(Box::new(next_level(entered, None))))
    else {
      panic!("the level change was taken");
    };

    assert_eq!(state.level.graph_level, Some(LEVEL), "the level played is kept");
    assert_eq!(state.level.entered, 0);

    error
  };

  assert_eq!(
    refusal(travel_state(), None),
    GameError::Level(GameLevelError::LevelOffGraph {
      level: String::from("jupiter")
    })
  );
  assert_eq!(
    refusal(travel_state(), Some(NEXT_LEVEL + 1)),
    GameError::Level(GameLevelError::ArrivalNotFound {
      level: String::from("jupiter")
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
    GameCommand::ReplaceLevel(Box::new(next_level(Some(NEXT_LEVEL), navigation_grid)))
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
