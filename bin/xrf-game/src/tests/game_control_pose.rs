use std::time::{Duration, Instant};

use serde_json::Value;
use xrf_game_loop::{GameLoop, LoopClock, LoopCommandLog, LoopSession, LoopStepper};
use xrf_game_wire::{GamePoseCamera, GameRequestKind};
use xrf_math::glam::Vec3;

use crate::control::game_control_pose::GameControlPose;
use crate::control::game_control_read::GameControlRead;
use crate::state::game_command::GameCommand;
use crate::state::game_pause_reason::GamePauseReason;
use crate::state::game_state::GameState;
use crate::tests::fixtures::state;
use crate::view::game_camera_manager::GameCameraManager;

/// Upper bound for every wait, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(5);

/// Starts a loop stepping the test field in `session`.
fn start(session: LoopSession<GameState>) -> GameLoop<GameState> {
  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);

  GameLoop::start(LoopStepper::new(clock.get_step(), state()), clock, session).expect("the loop starts")
}

/// Starts a loop replaying a command-free recording longer than any test runs.
fn start_replaying() -> GameLoop<GameState> {
  let mut log: LoopCommandLog<GameCommand> = LoopCommandLog::default();

  log.end_at(1_000_000);

  start(LoopSession {
    replay: Some(log.into()),
    ..LoopSession::default()
  })
}

fn pose(camera: GamePoseCamera) -> GameControlPose {
  GameControlPose {
    position: [300.0, 80.0, -40.0],
    target: Some([300.0, 80.0, 0.0]),
    camera,
    is_covered: false,
  }
}

#[test]
fn poses_the_free_camera_while_paused_and_during_a_replay() {
  let paused: GameLoop<GameState> = start(LoopSession {
    paused_by: Some(GamePauseReason::DEVELOPER),
    ..LoopSession::default()
  });
  let replaying: GameLoop<GameState> = start_replaying();

  for game_loop in [&paused, &replaying] {
    let camera_manager: GameCameraManager = GameCameraManager::default();
    let now: Instant = Instant::now();
    let answer: Value = pose(GamePoseCamera::Free)
      .stand(Some(game_loop), &camera_manager, now)
      .expect("taken");

    assert_eq!(answer["camera"], "free");
    assert_eq!(answer["view"], "free");
    assert!(answer["taken"].is_null(), "taken at once: {answer}");
    assert_eq!(answer["positionM"], serde_json::json!([300.0, 80.0, -40.0]));
    assert_eq!(
      camera_manager
        .get_free_flight()
        .map(|flight| flight.get_camera(now).position),
      Some(Vec3::new(300.0, 80.0, -40.0))
    );
  }
}

#[test]
fn refuses_the_actor_pose_during_a_replay_but_takes_it_paused_for_the_next_step() {
  let camera_manager: GameCameraManager = GameCameraManager::default();
  let replaying: GameLoop<GameState> = start_replaying();
  let refused: Option<String> = pose(GamePoseCamera::Actor)
    .stand(Some(&replaying), &camera_manager, Instant::now())
    .err();

  assert!(
    refused
      .as_deref()
      .is_some_and(|reason| reason.starts_with("Not taken: the game replays")),
    "{refused:?}"
  );

  let paused: GameLoop<GameState> = start(LoopSession::default());

  paused
    .pause(GamePauseReason::DEVELOPER)
    .recv_timeout(WAIT)
    .expect("the loop takes the pause");

  let answer: Value = pose(GamePoseCamera::Actor)
    .stand(Some(&paused), &camera_manager, Instant::now())
    .expect("taken");

  assert_eq!(answer["camera"], "actor");
  assert_eq!(answer["view"], "actor");
  assert_eq!(answer["taken"], "Taken once the game steps again");
}

#[test]
fn refuses_on_receipt_a_pose_that_is_no_finite_place_and_one_while_the_game_opens() {
  let camera_manager: GameCameraManager = GameCameraManager::default();

  // The check the game runs as it takes a request, before anything is stood.
  for coordinate in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 1.0e30, -200_000.0] {
    for camera in [GamePoseCamera::Free, GamePoseCamera::Actor] {
      let refused: Option<String> = GameRequestKind::Pose {
        position: [0.0, coordinate, 0.0],
        target: [0.0, 0.0, 1.0],
        camera,
        fade: false,
      }
      .check();

      assert_eq!(
        refused.as_deref(),
        Some("a pose's position and target must be finite numbers of at most 100000 m either way"),
        "{coordinate} {camera:?}"
      );
    }
  }

  assert_eq!(
    pose(GamePoseCamera::Free)
      .stand(None, &camera_manager, Instant::now())
      .err()
      .as_deref(),
    Some(GameControlRead::NO_LOOP)
  );
}
