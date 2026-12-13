use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_game_combat::ViewState;
use xrf_game_loop::{GameLoop, LoopClock, LoopFrame, LoopRead, LoopSession, LoopSnapshots, LoopStepper};
use xrf_game_movement::{
  MovementAction, MovementCamera, MovementCommand, MovementHeading, MovementInput, MovementInputKind,
  MovementInputState, MovementMode, WalkStance,
};
use xrf_game_objects::{ObjectId, ObjectTeleports, TeleportKind};
use xrf_math::glam::Vec3;
use xrf_renderer_contract::RenderSettleReport;
use xrf_world::{WorldHostCamera, WorldHostClock, WorldHostPause, WorldViewProvider};

use crate::state::game_command::GameCommand;
use crate::state::game_frame::GameFrame;
use crate::state::game_inventory_frame::GameInventoryFrame;
use crate::state::game_pause_reason::GamePauseReason;
use crate::state::game_state::GameState;
use crate::state::game_view_provider::GameViewProvider;
use crate::tests::fixtures::state;
use crate::view::game_camera_manager::GameCameraManager;
use crate::view::game_cover::GameCover;
use crate::view::game_drawn_camera::GameDrawnCamera;
use crate::view::game_view_marks::GameViewMarks;

/// Upper bound for every wait, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(5);

/// Reads the snapshots now, once a frame exists.
fn read(game_loop: &GameLoop<GameState>) -> LoopRead<GameFrame> {
  game_loop.get_snapshots().read(Instant::now()).expect("a frame")
}

fn assert_near(actual: Vec3, expected: Vec3) {
  assert!(actual.abs_diff_eq(expected, 1e-3), "{actual} is not {expected}");
}

/// Creates snapshots with one tick of a game whose player stands at `camera`, published at `at`.
fn publish_standing(camera: MovementCamera, at: Instant) -> Arc<LoopSnapshots<GameFrame>> {
  let snapshots: Arc<LoopSnapshots<GameFrame>> = Arc::new(LoopSnapshots::default());
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), state());

  stepper
    .step([GameCommand::Movement(MovementCommand::SetCamera(camera))])
    .expect("a step");
  snapshots.publish(at, stepper.get_frame());

  snapshots
}

/// Creates the input for a key bound to `action` pressed or released.
fn press(action: MovementAction, is_pressed: bool) -> MovementInputKind {
  MovementInputKind::Action { action, is_pressed }
}

#[test]
fn starts_the_flight_where_the_actor_view_stands_and_flies_it_apart_from_the_actor() {
  let at: Instant = Instant::now();
  let actor: MovementCamera = MovementCamera::looking_at(Vec3::new(4.0, 5.0, 6.0), Vec3::new(4.0, 5.0, 7.0));
  let snapshots: Arc<LoopSnapshots<GameFrame>> = publish_standing(actor, at);
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
  let view: GameViewProvider = GameViewProvider::new(
    Arc::clone(&snapshots),
    Arc::clone(&camera_manager),
    WorldHostCamera::default(),
  );
  let read: LoopRead<GameFrame> = snapshots.read(at).expect("a frame");
  let before: MovementCamera = view.get_camera(&read, at).camera;

  assert!(camera_manager.follow_free(camera_manager.get_actor_camera(&read), at));

  // Entered, the view stands where the actor's did: no cut.
  assert_eq!(view.get_camera(&read, at).camera, before);

  // Forward held a second flies 10 m along `+z`; a quarter turn right then faces `+x`; the actor's view is unmoved.
  camera_manager.press_free(press(MovementAction::Forward, true), at);
  assert_near(
    view.get_camera(&read, at + Duration::from_secs(1)).camera.position,
    Vec3::new(4.0, 5.0, 16.0),
  );
  camera_manager.turn_free(
    std::f32::consts::FRAC_PI_2 / 0.0025,
    0.0,
    0.0025,
    at + Duration::from_secs(1),
  );

  let turned: MovementCamera = view.get_camera(&read, at + Duration::from_secs(2)).camera;

  assert_near(turned.position, Vec3::new(14.0, 5.0, 16.0));
  assert_near(turned.get_forward(), Vec3::X);
  assert_eq!(camera_manager.get_actor_camera(&read), before);
  assert_eq!(
    camera_manager.get_control_rotation().take_changed(),
    None,
    "the control rotation never turned"
  );
}

#[test]
fn draws_the_actor_view_from_the_latest_tick_on_leaving() {
  let at: Instant = Instant::now();
  let actor: MovementCamera = MovementCamera::looking_at(Vec3::new(4.0, 5.0, 6.0), Vec3::new(5.0, 5.0, 6.0));
  let snapshots: Arc<LoopSnapshots<GameFrame>> = publish_standing(actor, at);
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
  let view: GameViewProvider = GameViewProvider::new(
    Arc::clone(&snapshots),
    Arc::clone(&camera_manager),
    WorldHostCamera::default(),
  );

  camera_manager.get_control_rotation().face(actor.get_heading());
  assert!(camera_manager.follow_free(MovementCamera::looking_at(Vec3::new(400.0, 90.0, 0.0), Vec3::ZERO), at));
  camera_manager.press_free(press(MovementAction::Back, true), at);

  let read: LoopRead<GameFrame> = snapshots.read(at).expect("a frame");

  assert_near(view.get_camera(&read, at).camera.position, Vec3::new(400.0, 90.0, 0.0));
  assert!(camera_manager.follow_actor());
  assert!(!camera_manager.follow_actor(), "left once");

  // The actor's view afresh: where the latest tick stands, facing the control rotation, nothing of the flight carried.
  let left: MovementCamera = view.get_camera(&read, at + Duration::from_secs(1)).camera;

  assert_near(left.position, actor.position);
  assert_near(left.get_forward(), actor.get_forward());
}

#[test]
fn flies_the_free_camera_while_the_loop_is_held() {
  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);
  let game_loop: GameLoop<GameState> = GameLoop::start(
    LoopStepper::new(clock.get_step(), state()),
    clock,
    LoopSession {
      paused_by: Some(GamePauseReason::DEVELOPER),
      ..LoopSession::default()
    },
  )
  .expect("the loop starts");
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
  let view: GameViewProvider = GameViewProvider::new(
    Arc::clone(game_loop.get_snapshots()),
    Arc::clone(&camera_manager),
    WorldHostCamera::default(),
  );
  let deadline: Instant = Instant::now() + WAIT;

  while game_loop.get_snapshots().get_latest().is_none() {
    assert!(Instant::now() < deadline, "the loop never published its first frame");
    std::thread::sleep(Duration::from_millis(1));
  }

  let paused: LoopRead<GameFrame> = read(&game_loop);
  let at: Instant = Instant::now();

  assert!(game_loop.get_snapshots().is_paused());
  assert!(camera_manager.follow_free(MovementCamera::default(), at));
  camera_manager.press_free(press(MovementAction::Up, true), at);

  // Two frames half a second apart stand 5 m apart while the loop stands at one tick.
  let first: Vec3 = view
    .get_camera(&paused, at + Duration::from_millis(500))
    .camera
    .position;
  let second: Vec3 = view.get_camera(&paused, at + Duration::from_secs(1)).camera.position;

  assert_near(second - first, Vec3::new(0.0, 5.0, 0.0));
  assert_eq!(read(&game_loop).latest.tick, paused.latest.tick);
}

/// Loop tick length, as the game runs it.
const TICK: Duration = Duration::from_millis(10);

/// Creates the frame of `tick` with the camera moved to `position`, with no earlier teleport.
fn create_frame(tick: u64, position: Vec3) -> LoopFrame<GameFrame> {
  LoopFrame {
    tick,
    restores: 0,
    state: GameFrame {
      camera: MovementCamera::facing(position, MovementHeading::default()),
      view: ViewState::default(),
      teleports: ObjectTeleports::default(),
      held: MovementInputState::default(),
      feet: position,
      mode: MovementMode::Fly,
      stance: WalkStance::Standing,
      lean: 0.0,
      control: 0.0,
      gait: None,
      ground: None,
      time_of_day: 0.0,
      elapsed: 0,
      time_factor: 1.0,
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
    },
  }
}

/// Returns the instant of tick `index` from `start`, every tick on time.
fn tick_at(start: Instant, index: usize) -> Instant {
  start + TICK * u32::try_from(index).expect("it fits")
}

/// Returns where the actor view is drawn at `now` from camera positions `ticks` from `start`, published on time, using
/// the latest tick at or before `now` and the one before it.
fn draw_at(ticks: &[Vec3], start: Instant, now: Instant) -> Vec3 {
  let ticks_past: u128 = now.saturating_duration_since(start).as_nanos() / TICK.as_nanos();
  let latest: usize = usize::try_from(ticks_past).expect("it fits").clamp(1, ticks.len() - 1);
  let snapshots: LoopSnapshots<GameFrame> = LoopSnapshots::default();

  for index in [latest - 1, latest] {
    let tick: u64 = u64::try_from(index).expect("it fits");

    snapshots.publish(tick_at(start, index), create_frame(tick, ticks[index]));
  }

  let read: LoopRead<GameFrame> = snapshots.read(now).expect("a frame");

  GameCameraManager::default().get_actor_camera(&read).position
}

/// Returns the camera position at `then` between `ticks` from `start`.
fn stand_at(ticks: &[Vec3], start: Instant, then: Instant) -> Vec3 {
  let ticks_past: f32 = then.saturating_duration_since(start).as_secs_f32() / TICK.as_secs_f32();
  let index: usize = (ticks_past.floor() as usize).min(ticks.len() - 2);

  ticks[index].lerp(ticks[index + 1], ticks_past - index as f32)
}

/// Asserts every frame at 60 and 144 per second over `ticks`, from the second to the next-to-last tick, is drawn within
/// `tolerance` metres of the actor position a tick earlier.
fn assert_drawn_a_tick_behind(ticks: &[Vec3], tolerance: f32) {
  let start: Instant = Instant::now();

  for period in [Duration::from_secs(1) / 60, Duration::from_secs(1) / 144] {
    let mut now: Instant = tick_at(start, 2) + Duration::from_micros(300);

    while now < tick_at(start, ticks.len() - 2) {
      let drawn: Vec3 = draw_at(ticks, start, now);
      let stood: Vec3 = stand_at(ticks, start, now - TICK);

      assert!(
        drawn.abs_diff_eq(stood, tolerance),
        "{drawn} against {stood} at {:?}",
        now - start
      );
      now += period;
    }
  }
}

#[test]
fn draws_the_actor_view_between_the_two_latest_ticks_by_the_frames_instant_facing_the_look_now() {
  let start: Instant = Instant::now();
  let snapshots: LoopSnapshots<GameFrame> = LoopSnapshots::default();
  let camera_manager: GameCameraManager = GameCameraManager::default();
  let look: MovementHeading = MovementHeading { yaw: 1.0, pitch: -0.25 };

  snapshots.publish(start, create_frame(1, Vec3::ZERO));
  snapshots.publish(tick_at(start, 1), create_frame(2, Vec3::new(0.1, 0.02, 0.0)));
  camera_manager.get_control_rotation().face(look);

  // A quarter of a tick past the latest's instant, a quarter of the way from the earlier tick to it; the control
  // rotation's turn, which no tick has taken, faced at once.
  let at: Instant = tick_at(start, 1) + TICK / 4;
  let read: LoopRead<GameFrame> = snapshots.read(at).expect("a frame");
  let drawn: MovementCamera = camera_manager.get_actor_camera(&read);

  assert_near(drawn.position, Vec3::new(0.025, 0.005, 0.0));
  assert_near(
    drawn.get_forward(),
    MovementCamera::facing(Vec3::ZERO, look).get_forward(),
  );
}

#[test]
fn draws_a_steady_walk_a_tick_behind_where_the_actor_stands_at_each_frame() {
  // A run at 2.8 m/s along `+x`, rising gently: 2.8 cm and 0.4 mm a tick.
  let ticks: Vec<Vec3> = (0..40_u8)
    .map(|index| Vec3::new(0.028, 0.000_4, 0.0) * f32::from(index))
    .collect();

  assert_drawn_a_tick_behind(&ticks, 1e-4);
}

#[test]
fn draws_a_step_up_a_landing_and_a_wall_met_within_a_millimetre_of_where_the_actor_stood() {
  // A run along `+x` at 2.8 cm a tick: stepping up 5 cm in the fifth tick; falling 6 cm a tick and landing in it; or
  // stopped dead by a wall in it.
  let step_up: Vec<Vec3> = (0..12_u8)
    .map(|index| Vec3::new(0.028 * f32::from(index), if index >= 5 { 0.05 } else { 0.0 }, 0.0))
    .collect();
  let landing: Vec<Vec3> = (0..12_u8)
    .map(|index| Vec3::new(0.028 * f32::from(index), -0.06 * f32::from(index.min(5)), 0.0))
    .collect();
  let wall: Vec<Vec3> = (0..12_u8)
    .map(|index| Vec3::new(0.028 * f32::from(index.min(5)), 0.0, 0.0))
    .collect();

  for ticks in [step_up, landing, wall] {
    assert_drawn_a_tick_behind(&ticks, 1e-3);
  }
}

#[test]
fn holds_the_actor_view_at_the_latest_tick_however_late_the_next() {
  let start: Instant = Instant::now();
  let ticks: [Vec3; 2] = [Vec3::ZERO, Vec3::new(0.028, 0.0, 0.0)];

  // A stall, nothing guessed past it: the latest tick's place from a tick past its instant on.
  for late in [TICK, Duration::from_millis(50), Duration::from_secs(1)] {
    assert_near(draw_at(&ticks, start, tick_at(start, 1) + late), ticks[1]);
  }
}

#[test]
fn draws_a_camera_stood_far_off_there_at_once_without_sweeping_across_the_level() {
  let start: Instant = Instant::now();
  let snapshots: LoopSnapshots<GameFrame> = LoopSnapshots::default();
  let camera_manager: GameCameraManager = GameCameraManager::default();
  let walking: Vec3 = Vec3::new(10.0, 2.0, 10.0);
  let posed: Vec3 = Vec3::new(-400.0, 60.0, 300.0);
  let draw = |at: Instant| -> Vec3 {
    let read: LoopRead<GameFrame> = snapshots.read(at).expect("a frame");

    camera_manager.get_actor_camera(&read).position
  };

  snapshots.publish(start, create_frame(1, walking));

  // A pose stands the camera elsewhere, counted: drawn there from the tick's own instant, never between.
  let mut stood: LoopFrame<GameFrame> = create_frame(2, posed);

  stood.state.teleports = ObjectTeleports { count: 1, cuts: 1 };
  snapshots.publish(tick_at(start, 1), stood);

  for at in [tick_at(start, 1), tick_at(start, 1) + TICK / 2] {
    assert_near(draw(at), posed);
  }

  // Walking on from there, drawn between the ticks again.
  let on: Vec3 = posed + Vec3::new(0.028, 0.0, 0.0);
  let mut walked: LoopFrame<GameFrame> = create_frame(3, on);

  walked.state.teleports = ObjectTeleports { count: 1, cuts: 1 };
  snapshots.publish(tick_at(start, 2), walked);
  assert_near(draw(tick_at(start, 2) + TICK / 2), posed.lerp(on, 0.5));
}

#[test]
fn holds_the_view_the_day_and_the_world_still_while_paused() {
  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);
  let step: Duration = clock.get_step();
  let game_loop: GameLoop<GameState> =
    GameLoop::start(LoopStepper::new(step, state()), clock, LoopSession::default()).expect("the loop starts");
  let provider: GameViewProvider = GameViewProvider::new(
    Arc::clone(game_loop.get_snapshots()),
    Arc::new(GameCameraManager::default()),
    WorldHostCamera::default(),
  );

  let started: Vec3 = game_loop
    .get_snapshots()
    .get_latest()
    .expect("the frame the loop starts with")
    .state
    .camera
    .position;

  game_loop
    .send(GameCommand::Movement(MovementCommand::Input(MovementInput {
      at: Duration::ZERO,
      kind: MovementInputKind::Action {
        action: MovementAction::Forward,
        is_pressed: true,
      },
    })))
    .expect("the loop takes the command");

  let deadline: Instant = Instant::now() + WAIT;

  // Moved on two ticks running, so the two latest frames both stand past the start.
  while game_loop
    .get_snapshots()
    .read(Instant::now())
    .is_none_or(|read: LoopRead<GameFrame>| read.previous.state.camera.position == started)
  {
    assert!(Instant::now() < deadline, "the player never moved");
    std::thread::sleep(Duration::from_millis(1));
  }

  // Running, the view stands a tick behind, at the earlier tick at the latest's instant, while the player moves on,
  // the day runs at its factor and the world plays.
  let latest_at: Instant = read(&game_loop).latest_at;
  let running: LoopRead<GameFrame> = game_loop.get_snapshots().read(latest_at).expect("a frame");
  let behind: MovementCamera = provider.get_camera(&running, latest_at).camera;

  assert_eq!(behind.position, running.previous.state.camera.position);
  assert_ne!(behind.position, running.latest.state.camera.position);
  assert_eq!(provider.get_clock(&running).rate, running.latest.state.time_factor);
  assert_eq!(provider.read(latest_at).pause, None);

  game_loop
    .pause(GamePauseReason::DEVELOPER)
    .recv_timeout(WAIT)
    .expect("the loop takes the pause");

  // Paused, the view stands where the latest tick left it at any instant, the day holds there and so does the world,
  // at the loop's time of that tick.
  let paused_at: Instant = read(&game_loop).latest_at;
  let paused: LoopRead<GameFrame> = game_loop.get_snapshots().read(paused_at).expect("a frame");

  assert_eq!(
    provider.get_camera(&paused, paused_at).camera.position,
    paused.latest.state.camera.position
  );
  assert_eq!(
    provider.get_clock(&paused),
    WorldHostClock {
      time: paused.latest.state.time_of_day,
      rate: 0.0,
    }
  );
  assert_eq!(
    provider.read(paused_at).pause,
    Some(WorldHostPause {
      at: step * u32::try_from(paused.latest.tick).expect("a short run"),
    })
  );
}

#[test]
fn tells_each_drawn_frame_the_strongest_jump_since_the_frame_drawn_before() {
  let start: Instant = Instant::now();
  let snapshots: LoopSnapshots<GameFrame> = LoopSnapshots::default();
  let camera_manager: GameCameraManager = GameCameraManager::default();
  let publish = |tick: usize, teleports: ObjectTeleports, restores: u64| {
    let mut frame: LoopFrame<GameFrame> = create_frame(u64::try_from(tick).expect("it fits"), Vec3::ZERO);

    frame.state.teleports = teleports;
    frame.restores = restores;
    snapshots.publish(tick_at(start, tick), frame);
  };
  let mut drawn: Option<GameViewMarks> = None;
  let mut draw = |tick: usize| -> Option<TeleportKind> {
    let read: LoopRead<GameFrame> = snapshots.read(tick_at(start, tick)).expect("a frame");

    camera_manager
      .get_drawn_camera(&read, tick_at(start, tick), &mut drawn)
      .teleport
  };
  let snap: ObjectTeleports = ObjectTeleports { count: 1, cuts: 0 };
  let cut: ObjectTeleports = ObjectTeleports { count: 2, cuts: 1 };

  publish(0, ObjectTeleports::default(), 0);
  assert_eq!(
    draw(0),
    Some(TeleportKind::Cut),
    "the first frame drawn starts the view"
  );
  assert_eq!(draw(0), None, "drawn again on the same tick");

  publish(1, ObjectTeleports::default(), 0);
  assert_eq!(draw(1), None, "moved on");

  publish(2, snap, 0);
  assert_eq!(draw(2), Some(TeleportKind::Snap));

  // Two ticks drawn as one frame: a cut, then a move, still a cut.
  publish(3, cut, 0);
  publish(4, cut, 0);
  assert_eq!(draw(4), Some(TeleportKind::Cut));

  publish(5, cut, 1);
  assert_eq!(draw(5), Some(TeleportKind::Cut), "a load put in place");

  // The free camera's own jumps are the view's; its start from the view, its flight and the actor's teleports while it
  // flies are not.
  assert!(camera_manager.follow_free(MovementCamera::default(), tick_at(start, 5)));
  assert_eq!(draw(5), None, "started where the view stood");
  camera_manager.press_free(press(MovementAction::Forward, true), tick_at(start, 5));
  publish(6, ObjectTeleports { count: 3, cuts: 2 }, 1);
  assert_eq!(draw(6), None, "flown on while the actor was stood elsewhere");
  camera_manager.stand_free(MovementCamera::default(), tick_at(start, 6));
  assert_eq!(draw(6), Some(TeleportKind::Cut), "stood elsewhere");
  assert!(camera_manager.follow_actor());
  assert_eq!(draw(6), Some(TeleportKind::Cut), "back on the actor");
  assert_eq!(draw(6), None);
}

/// A view made for a game or a level shown anew draws its first frame as a cut, whatever the camera manager it shares
/// with the view before saw last.
#[test]
fn cuts_the_first_frame_of_each_view_made_however_alike_the_game_before() {
  let at: Instant = Instant::now();
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
  let snapshots: Arc<LoopSnapshots<GameFrame>> = Arc::new(LoopSnapshots::default());
  let view = || -> GameViewProvider {
    GameViewProvider::new(
      Arc::clone(&snapshots),
      Arc::clone(&camera_manager),
      WorldHostCamera::default(),
    )
  };

  snapshots.publish(at, create_frame(0, Vec3::ZERO));

  let read: LoopRead<GameFrame> = snapshots.read(at).expect("a frame");
  let before: GameViewProvider = view();

  assert_eq!(before.get_camera(&read, at).teleport, Some(TeleportKind::Cut));
  assert_eq!(before.get_camera(&read, at).teleport, None);
  assert_eq!(view().get_camera(&read, at).teleport, Some(TeleportKind::Cut));
}

/// Each cut the drawn view declares takes the next number, a load put in place's marked as the restore's, and a cover
/// takes the view's next jump, however short, for a cut of its own: the frame drawing it, and every one after until
/// that number settled, carries a whole fade with its camera.
#[test]
fn numbers_each_declared_cut_and_covers_a_jump_until_its_own_settles() {
  let start: Instant = Instant::now();
  let snapshots: LoopSnapshots<GameFrame> = LoopSnapshots::default();
  let camera_manager: GameCameraManager = GameCameraManager::default();
  let publish = |tick: usize, teleports: ObjectTeleports, restores: u64| {
    let mut frame: LoopFrame<GameFrame> = create_frame(u64::try_from(tick).expect("it fits"), Vec3::ZERO);

    frame.state.teleports = teleports;
    frame.restores = restores;
    snapshots.publish(tick_at(start, tick), frame);
  };
  let mut drawn: Option<GameViewMarks> = None;
  let mut draw = |tick: usize| -> GameDrawnCamera {
    let read: LoopRead<GameFrame> = snapshots.read(tick_at(start, tick)).expect("a frame");

    camera_manager.get_drawn_camera(&read, tick_at(start, tick), &mut drawn)
  };
  let settle = |settled: u64| RenderSettleReport {
    scene: 1,
    settled,
    is_hidden: false,
  };

  publish(0, ObjectTeleports::default(), 0);
  assert_eq!(draw(0).cut, 1, "the first frame drawn");
  publish(1, ObjectTeleports { count: 1, cuts: 0 }, 0);
  assert_eq!(
    (draw(1).teleport, draw(1).cut),
    (Some(TeleportKind::Snap), 1),
    "a snap numbers no cut"
  );
  publish(2, ObjectTeleports { count: 1, cuts: 0 }, 1);
  assert_eq!(draw(2).cut, 2, "a load put in place");
  assert_eq!(camera_manager.get_restored_cut(), 2);

  camera_manager.cover(tick_at(start, 2));
  publish(3, ObjectTeleports { count: 2, cuts: 0 }, 1);

  let covered: GameDrawnCamera = draw(3);

  assert_eq!(
    (covered.teleport, covered.cut),
    (Some(TeleportKind::Cut), 3),
    "a covered snap"
  );
  assert!(
    (covered.fade - 1.0).abs() < 1e-6,
    "the frame drawing the jump is blacked out"
  );
  assert_eq!(camera_manager.get_restored_cut(), 2);

  camera_manager.advance_cover(settle(2), tick_at(start, 3));
  assert!((draw(3).fade - 1.0).abs() < 1e-6, "an earlier cut settled");

  camera_manager.advance_cover(settle(3), tick_at(start, 3));
  assert!((draw(3).fade - 1.0).abs() < 1e-6, "lifting from here");

  camera_manager.advance_cover(settle(3), tick_at(start, 3) + GameCover::FADE);

  let faded: Instant = tick_at(start, 3) + GameCover::FADE;
  let read: LoopRead<GameFrame> = snapshots.read(faded).expect("a frame");

  assert!(
    camera_manager.get_drawn_camera(&read, faded, &mut drawn).fade.abs() < 1e-6,
    "gone"
  );
}
