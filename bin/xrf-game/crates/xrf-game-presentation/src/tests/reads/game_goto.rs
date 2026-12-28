use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use xray_spawn::ClsId;
use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::{GameLoop, LoopCommandLog, LoopSession};
use xrf_game_movement::MovementCamera;
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry, PlacementKey, StoryId};
use xrf_game_server::fixtures::fixture_server::wait_line;
use xrf_game_state::fixtures::fixture_states::{CommandCount, LEVEL, NEXT_LEVEL, record, start_loop, state};
use xrf_game_state::{GameCommand, GamePauseReason, GameState};
use xrf_math::glam::Vec3;

use crate::console::context::game_console_camera::GameConsoleCamera;
use crate::console::game_console::GameConsole;
use crate::fixtures::fixture_console::run_line;
use crate::tests::fixtures::console;
use crate::view::game_camera_manager::GameCameraManager;

/// Stalker 2 is online, stalker 5 holds a PDA far away, and one more is on another level.
struct Field {
  state: GameState,
  pda: ObjectId,
  far: ObjectId,
}

fn field() -> Field {
  let mut state: GameState = state();
  let objects: &mut ObjectRegistry = &mut state.world.objects;
  let pda: ObjectId = objects
    .create(
      ObjectRecord {
        placement: Some(PlacementKey::new(Some("shore"), "pda").expect("a key")),
        story_id: Some(StoryId::new("lost_pda")),
        ..record(String::from("pda"), ClsId::Artefact, Vec3::new(999.0, 0.0, 999.0))
      },
      Some(*LEVEL),
    )
    .expect("a slot");
  let far: ObjectId = objects
    .create(
      record(String::from("stalker_far"), ClsId::AiStlS, Vec3::new(0.0, 0.0, 5.0)),
      Some(*NEXT_LEVEL),
    )
    .expect("a slot");

  assert!(objects.transfer(pda, Some(ObjectId::of_index(5)), 0));
  objects.bring_online(ObjectId::of_index(2), 0);

  Field { state, pda, far }
}

fn go(
  console: &mut GameConsole,
  game: &GameLoop<GameState>,
  camera_manager: &Arc<GameCameraManager>,
  line: &str,
) -> ConsoleAnswer {
  wait_line(&mut run_line(console, Some(game), camera_manager, line))
}

fn free_position(camera_manager: &GameCameraManager) -> Option<Vec3> {
  camera_manager
    .get_free_flight()
    .map(|flight| flight.get_camera(Instant::now()).position)
}

fn assert_near(actual: Option<Vec3>, expected: Vec3) {
  assert!(
    actual.is_some_and(|actual| actual.abs_diff_eq(expected, 1e-3)),
    "{actual:?} is not {expected}"
  );
}

#[test]
fn stands_the_free_camera_off_an_online_object_and_an_offline_one_looking_at_each() {
  let Field { state, .. } = field();
  let game: GameLoop<GameState> = start_loop(state, LoopSession::default());
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
  let mut console: GameConsole = console();

  // Stalker 2 is 40 m along `+z` from the actor's view at the origin; the camera stops on the near side, raised.
  let online: ConsoleAnswer = go(&mut console, &game, &camera_manager, "camera goto 2");

  assert!(!online.is_failed, "{online:?}");
  assert_eq!(online.lines[0], "2 stalker_2 stands at x 0.0 y 0.0 z 40.0");
  assert_near(free_position(&camera_manager), Vec3::new(0.0, 2.0, 36.0));

  let camera: MovementCamera = camera_manager
    .get_free_flight()
    .map(|flight| flight.get_camera(Instant::now()))
    .expect("a flight");

  assert!(
    camera
      .get_forward()
      .abs_diff_eq((Vec3::new(0.0, 1.0, 40.0) - camera.position).normalize(), 1e-4),
    "it looks at the object"
  );

  // Stalker 5 is offline, and the camera comes from its current place.
  assert!(!go(&mut console, &game, &camera_manager, "camera goto 5").is_failed);
  assert_near(free_position(&camera_manager), Vec3::new(0.0, 2.0, 96.0));
  assert_eq!(
    GameConsoleCamera::place_near(Vec3::new(0.0, 0.0, 100.0), None).position,
    Vec3::new(0.0, 2.0, 96.0),
    "with no view, from `-z`"
  );
}

#[test]
fn stands_at_a_held_objects_holder_saying_so_by_its_id_key_or_story_id() {
  let Field { state, pda, .. } = field();
  let game: GameLoop<GameState> = start_loop(state, LoopSession::default());
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
  let answer: ConsoleAnswer = go(&mut console(), &game, &camera_manager, &format!("camera goto {pda}"));

  for name in ["shore.pda", "lost_pda"] {
    let named: ConsoleAnswer = go(&mut console(), &game, &camera_manager, &format!("camera goto {name}"));

    assert_eq!(named.lines[0], answer.lines[0], "{name}");
  }

  assert!(!answer.is_failed, "{answer:?}");
  assert_eq!(answer.lines[0], format!("{pda} pda stands at x 0.0 y 0.0 z 100.0"));
  assert_eq!(
    answer.lines[1],
    "It is held by 5 stalker_5, online: shown where its holder stands"
  );
  assert_near(free_position(&camera_manager), Vec3::new(0.0, 2.0, 96.0));
}

#[test]
fn refuses_a_missing_object_one_on_another_level_and_a_name_of_none() {
  let Field { state, far, .. } = field();
  let game: GameLoop<GameState> = start_loop(state, LoopSession::default());
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
  let mut console: GameConsole = console();

  assert_eq!(
    go(&mut console, &game, &camera_manager, "camera goto 999999"),
    ConsoleAnswer::fail("No object 999999: the registry holds none by that id, or let it go")
  );
  assert_eq!(
    go(&mut console, &game, &camera_manager, &format!("camera goto {far}")),
    ConsoleAnswer::fail(format!(
      "{far} stalker_far stands on level hilltop, not on the actor's level shore: only the actor's level is shown"
    ))
  );
  assert!(go(&mut console, &game, &camera_manager, "camera goto stalker").is_failed);
  assert!(!camera_manager.is_free(), "a refusal stands nothing");
  assert!(
    wait_line(&mut run_line(&mut console, None, &camera_manager, "camera goto 2")).is_failed,
    "no game runs"
  );
}

fn replaying() -> LoopSession<GameState> {
  let mut log: LoopCommandLog<GameCommand> = LoopCommandLog::default();

  log.end_at(1_000_000);

  LoopSession {
    replay: Some(log.into()),
    ..LoopSession::default()
  }
}

#[test]
fn goes_while_paused_and_during_a_replay_sending_the_loop_nothing() {
  let paused: LoopSession<GameState> = LoopSession {
    paused_by: Some(GamePauseReason::DEVELOPER),
    ..LoopSession::default()
  };

  for session in [paused, replaying()] {
    let seen: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let game: GameLoop<GameState> = start_loop(
      field().state,
      LoopSession {
        observer: Some(Box::new(CommandCount(Arc::clone(&seen)))),
        ..session
      },
    );
    let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());

    assert!(!go(&mut console(), &game, &camera_manager, "camera goto 5").is_failed);
    assert!(camera_manager.is_free());
    assert_eq!(seen.load(Ordering::Relaxed), 0, "nothing recorded");
  }
}
