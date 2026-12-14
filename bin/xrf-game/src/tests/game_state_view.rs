//! The game state as presentation sees it: the view drawn from the loop's frames, the look the mouse turns, and the
//! reads that find objects on the level played.

use std::f32::consts::FRAC_PI_2;
use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_game_loop::{LoopRead, LoopSnapshots, LoopStepper};
use xrf_game_movement::{MovementAction, MovementCamera, MovementCommand, MovementHeading};
use xrf_game_objects::{ObjectId, ObjectPlace, ObjectRegistry};
use xrf_game_settings::GameInputSettings;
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
use crate::state::game_frame::GameFrame;
use crate::state::game_state::GameState;
use crate::tests::fixture_states::{
  LEVEL, SPAWN_LEVEL, assert_near, holds_player, player_id, press, state, stepper, travel_state,
};
use crate::view::game_camera_manager::GameCameraManager;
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
  // At the latest tick's instant, a tick behind it; 5 ms on, halfway between the two.
  assert_near(read(Duration::ZERO), previous);
  assert_near(read(Duration::from_millis(5)), previous + Vec3::new(0.0, 0.0, 0.05));
  // A stalled loop holds the view at the latest tick rather than guessing past it.
  assert_near(read(Duration::from_millis(10)), latest);
  assert_near(read(Duration::from_secs(1)), latest);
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

  stepper.step([press(MovementAction::Forward, true)]).expect("a step");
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
