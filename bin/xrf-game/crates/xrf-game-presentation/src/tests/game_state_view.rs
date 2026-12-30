//! Camera view drawn from the loop's frames and the control rotation.

use std::f32::consts::FRAC_PI_2;
use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_game_contract::{MovementAction, MovementHeading};
use xrf_game_loop::{LoopRead, LoopSnapshots, LoopStepper};
use xrf_game_movement::MovementCamera;
use xrf_game_settings::GameInputSettings;
use xrf_game_state::fixtures::fixture_states::{assert_near, press, stepper, world_command};
use xrf_game_state::{GameFrame, GameState, GameWorldCommand};
use xrf_math::glam::Vec3;
use xrf_renderer_contract::CameraJump;
use xrf_world::{WorldHostCamera, WorldHostView, WorldViewProvider};

use crate::view::game_camera_manager::GameCameraManager;
use crate::view::game_control_rotation::GameControlRotation;
use crate::view::game_view_provider::GameViewProvider;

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

  // Before the loop's first frame there is only the lens, on the viewport's own clock.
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
    .step([world_command(GameWorldCommand::Pose(MovementCamera::looking_at(
      Vec3::new(4.0, 5.0, 6.0),
      Vec3::new(5.0, 5.0, 6.0),
    )))])
    .expect("a step");
  snapshots.publish(now, stepper.get_frame());
  // The view uses the turned control rotation before any tick takes it.
  control_rotation.face(MovementHeading {
    yaw: -FRAC_PI_2,
    pitch: 0.0,
  });

  let read: WorldHostView = view.read(now);

  assert_near(read.camera.position, Vec3::new(4.0, 5.0, 6.0));
  assert_near(read.camera.forward, -Vec3::X);
  assert_near(read.camera.up, Vec3::Y);
  assert!((read.camera.field_of_view - 75.0).abs() < 1e-3);

  let clock = read.clock.expect("the game runs the day");

  assert!((clock.time - stepper.get_state().progress.time.get_time_of_day()).abs() < 1e-3);
  assert_eq!(clock.rate, 10.0);
  // The first frame is a cut, and the next one of the same tick is not.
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

  // Flying along `+z` at 10 m/s covers 10 cm a tick.
  stepper.step([press(MovementAction::Forward, true)]).expect("a step");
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
  // The view is a tick behind: at the latest tick's instant it is at the previous one, and 5 ms later halfway.
  assert_near(read(Duration::ZERO), previous);
  assert_near(read(Duration::from_millis(5)), previous + Vec3::new(0.0, 0.0, 0.05));
  // A stalled loop holds the view at the latest tick.
  assert_near(read(Duration::from_millis(10)), latest);
  assert_near(read(Duration::from_secs(1)), latest);
}

#[test]
fn turns_the_look_as_the_mouse_moves_and_sends_it_once_a_change() {
  let control_rotation: GameControlRotation = GameControlRotation::default();
  let sensitivity: f32 = GameInputSettings::SENSITIVITY;
  let quarter: f32 = FRAC_PI_2 / sensitivity;

  // A quarter turn right faces `+x`.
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

  // The pitch stops just short of straight down.
  control_rotation.turn(0.0, quarter * 3.0, sensitivity);
  assert!((control_rotation.get().pitch - MovementHeading::MOST_PITCH).abs() < 1e-4);

  // A heading set from the simulation is not sent back.
  control_rotation.face(MovementHeading::default());
  assert_eq!(control_rotation.take_changed(), None);
}
