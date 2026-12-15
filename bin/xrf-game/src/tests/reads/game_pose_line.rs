use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_loop::{GameLoop, LoopCommandLog, LoopSession};
use xrf_game_movement::MovementCamera;
use xrf_game_state::fixtures::fixture_states::{start_loop, state};
use xrf_game_state::{GameCommand, GamePauseReason, GameState};
use xrf_game_wire::{CommandDeclaration, CommandRefusal, CommandValues, GamePoseCamera, GameRequestKind};
use xrf_math::glam::Vec3;

use crate::console::game_console::GameConsole;
use crate::tests::fixtures::{console, run_line, wait_line};
use crate::tools::control::game_camera_pose_command::GameCameraPoseCommand;
use crate::tools::control::game_control_pose::GameControlPose;
use crate::view::game_camera_manager::GameCameraManager;

/// Upper bound for every wait, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(5);

/// Reads the actor camera from the loop state between two ticks.
fn read_actor(game: &GameLoop<GameState>) -> MovementCamera {
  game
    .snapshot(|stepper| *stepper.get_state().get_player_mover().expect("a mover").get_camera())
    .recv_timeout(WAIT)
    .expect("the loop answers")
}

/// Returns the free camera of `camera_manager` at `now`.
fn read_free(camera_manager: &GameCameraManager, now: Instant) -> Option<MovementCamera> {
  camera_manager.get_free_flight().map(|flight| flight.get_camera(now))
}

/// Reads `words` after `camera pose` against its declaration into the pose it stands.
fn read_pose(words: &str) -> Result<GameControlPose, CommandRefusal> {
  let values: CommandValues = CommandValues::read_words(&GameCameraPoseCommand::signature(), words)?;

  GameCameraPoseCommand::read_arguments(&values).map(GameCameraPoseCommand::create_pose)
}

#[test]
fn reads_every_form_of_the_line() {
  let pose = |position: [f32; 3], target: Option<[f32; 3]>, camera: GamePoseCamera| GameControlPose {
    position,
    target,
    camera,
    is_covered: false,
  };

  assert_eq!(
    read_pose("1 2 3"),
    Ok(pose([1.0, 2.0, 3.0], None, GamePoseCamera::Actor))
  );
  assert_eq!(
    read_pose(" 1 2 3  4 5 6 "),
    Ok(pose([1.0, 2.0, 3.0], Some([4.0, 5.0, 6.0]), GamePoseCamera::Actor))
  );
  assert_eq!(
    read_pose("1 2 3 free"),
    Ok(pose([1.0, 2.0, 3.0], None, GamePoseCamera::Free))
  );
  assert_eq!(
    read_pose("-1.5 2e2 3 4 5 6 free"),
    Ok(pose([-1.5, 200.0, 3.0], Some([4.0, 5.0, 6.0]), GamePoseCamera::Free))
  );
  assert_eq!(
    read_pose("1 2 3 4 5 6 free fade"),
    Ok(GameControlPose {
      is_covered: true,
      ..pose([1.0, 2.0, 3.0], Some([4.0, 5.0, 6.0]), GamePoseCamera::Free)
    })
  );
  assert_eq!(
    read_pose("1 2 3 fade"),
    Ok(GameControlPose {
      is_covered: true,
      ..pose([1.0, 2.0, 3.0], None, GamePoseCamera::Actor)
    })
  );

  for refused in [
    "",
    "free",
    "1 2",
    "1 2 3 4",
    "1 2 3 4 5 6 7",
    "a b c",
    "1 2 3 actor",
    "1 2 free 3",
    "1 2 3 fade free",
    "fade",
  ] {
    assert!(read_pose(refused).is_err(), "'{refused}'");
  }
}

#[test]
fn refuses_a_line_past_the_bridges_bounds_in_the_lines_words() {
  let mut console: GameConsole = console();
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
  let far: GameRequestKind = GameRequestKind::Pose {
    position: [0.0, 1.0e30, 0.0],
    target: [0.0, 0.0, 1.0],
    camera: GamePoseCamera::Actor,
    fade: false,
  };

  assert!(far.check().is_some(), "the bridge refuses the pose");

  for (line, refusal) in [
    (
      "camera pose 0 1e30 0",
      "position is 1e30, past its bounds -100000 to 100000",
    ),
    ("camera pose 0 0 0 0 NaN 0 free", "target is a finite number, not 'NaN'"),
    (
      "camera pose -200000 0 0",
      "position is -200000, past its bounds -100000 to 100000",
    ),
    ("camera pose 0 0 0 inf 0 0", "target is a finite number, not 'inf'"),
  ] {
    assert_eq!(
      wait_line(&mut run_line(&mut console, None, &camera_manager, line)),
      ConsoleAnswer::fail(refusal),
      "{line}"
    );
  }
}

#[test]
fn stands_the_same_free_camera_from_the_line_and_the_bridge_paused_or_replaying() {
  let mut replayed: LoopCommandLog<GameCommand> = LoopCommandLog::default();

  replayed.end_at(1_000_000);

  let paused: GameLoop<GameState> = start_loop(
    state(),
    LoopSession {
      paused_by: Some(GamePauseReason::DEVELOPER),
      ..LoopSession::default()
    },
  );
  let replaying: GameLoop<GameState> = start_loop(
    state(),
    LoopSession {
      replay: Some(replayed.into()),
      ..LoopSession::default()
    },
  );

  for game in [&paused, &replaying] {
    let by_line: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
    let by_bridge: GameCameraManager = GameCameraManager::default();
    let answer: ConsoleAnswer = wait_line(&mut run_line(
      &mut console(),
      Some(game),
      &by_line,
      "camera pose 300 80 -40 300 80 0 free",
    ));

    GameControlPose {
      position: [300.0, 80.0, -40.0],
      target: Some([300.0, 80.0, 0.0]),
      camera: GamePoseCamera::Free,
      is_covered: false,
    }
    .stand(Some(game), &by_bridge, Instant::now())
    .expect("taken");

    let now: Instant = Instant::now();

    assert_eq!(
      answer,
      ConsoleAnswer::succeed(vec![String::from(
        "Free camera at x 300.0 y 80.0 z -40.0; the actor stands where it was"
      )])
    );
    assert_eq!(read_free(&by_line, now), read_free(&by_bridge, now));
    assert_eq!(
      read_free(&by_line, now).map(|camera| camera.position),
      Some(Vec3::new(300.0, 80.0, -40.0))
    );
  }
}

#[test]
fn stands_the_same_actor_from_the_line_and_the_bridge_answered_at_its_tick() {
  let by_line: GameLoop<GameState> = start_loop(state(), LoopSession::default());
  let by_bridge: GameLoop<GameState> = start_loop(state(), LoopSession::default());
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
  let mut reply: ConsoleReply = run_line(
    &mut console(),
    Some(&by_line),
    &camera_manager,
    "camera pose 10 20 30 10 20 40",
  );

  assert!(
    matches!(reply, ConsoleReply::Later(_)),
    "answered at the tick taking it"
  );
  assert_eq!(
    wait_line(&mut reply),
    ConsoleAnswer::succeed(vec![String::from("Actor stood at x 10.0 y 20.0 z 30.0")])
  );

  GameControlPose {
    position: [10.0, 20.0, 30.0],
    target: Some([10.0, 20.0, 40.0]),
    camera: GamePoseCamera::Actor,
    is_covered: false,
  }
  .stand(Some(&by_bridge), &GameCameraManager::default(), Instant::now())
  .expect("taken");

  // The bridge's answers before its tick: read once a tick took it.
  let deadline: Instant = Instant::now() + WAIT;

  while read_actor(&by_bridge).position != Vec3::new(10.0, 20.0, 30.0) {
    assert!(Instant::now() < deadline, "the bridge's pose was never taken");
  }

  assert_eq!(read_actor(&by_line), read_actor(&by_bridge));
  assert!(
    !camera_manager.is_free(),
    "the actor's pose leaves the view on the actor"
  );
}

#[test]
fn refuses_the_actors_pose_in_a_replay_and_takes_it_paused_for_the_next_step_as_the_bridge_does() {
  let mut replayed: LoopCommandLog<GameCommand> = LoopCommandLog::default();

  replayed.end_at(1_000_000);

  let replaying: GameLoop<GameState> = start_loop(
    state(),
    LoopSession {
      replay: Some(replayed.into()),
      ..LoopSession::default()
    },
  );
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
  let refused: ConsoleAnswer = wait_line(&mut run_line(
    &mut console(),
    Some(&replaying),
    &camera_manager,
    "camera pose 1 2 3",
  ));
  let bridge: Option<String> = GameControlPose {
    position: [1.0, 2.0, 3.0],
    target: None,
    camera: GamePoseCamera::Actor,
    is_covered: false,
  }
  .stand(Some(&replaying), &camera_manager, Instant::now())
  .err();

  assert!(refused.is_failed);
  assert_eq!(Some(&refused.lines[0]), bridge.as_ref());
  assert!(
    refused.lines[0].starts_with("Not taken: the game replays"),
    "{refused:?}"
  );

  let paused: GameLoop<GameState> = start_loop(state(), LoopSession::default());

  paused
    .pause(GamePauseReason::DEVELOPER)
    .recv_timeout(WAIT)
    .expect("the loop takes the pause");

  assert_eq!(
    wait_line(&mut run_line(
      &mut console(),
      Some(&paused),
      &camera_manager,
      "camera pose 1 2 3"
    )),
    ConsoleAnswer::succeed(vec![
      String::from("Actor stood at x 1.0 y 2.0 z 3.0"),
      String::from("Taken once the game steps again"),
    ])
  );
}
