use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use xrf_game_command::{CommandAnswer, CommandDeclaration, CommandSignature, CommandValues};
use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_loop::{GameLoop, LoopCommandLog, LoopSession};
use xrf_game_movement::MovementCamera;
use xrf_game_server::GameServerLine;
use xrf_game_server::fixtures::fixture_server::wait_line;
use xrf_game_state::fixtures::fixture_states::{start_loop, state};
use xrf_game_state::{GameCommand, GamePauseReason, GameState};
use xrf_math::glam::Vec3;

use crate::console::commands::camera::game_camera_pose_answer::GameCameraPoseAnswer;
use crate::console::commands::camera::game_camera_pose_command::GameCameraPoseCommand;
use crate::console::game_console::GameConsole;
use crate::fixtures::fixture_console::{run_line, run_values};
use crate::tests::fixtures::console;
use crate::view::game_camera_manager::GameCameraManager;

/// Upper bound for every wait, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(5);

/// Starts a loop replaying a command-free recording longer than any test runs.
fn start_replaying() -> GameLoop<GameState> {
  let mut log: LoopCommandLog<GameCommand> = LoopCommandLog::default();

  log.end_at(1_000_000);

  start_loop(
    state(),
    LoopSession {
      replay: Some(log.into()),
      ..LoopSession::default()
    },
  )
}

/// `camera pose`'s values read from `given`, a call's arguments, against the signature the console registered it with,
/// as the game takes a call of its exposure (the bridge's `game_pose`).
fn read_call(console: &GameConsole, given: &Value) -> Result<CommandValues, String> {
  let signature: CommandSignature = console
    .find_signature(&GameCameraPoseCommand::signature().format_name())
    .expect("camera pose is registered");

  CommandValues::read_json(&signature, given).map_err(|refusal| refusal.to_string())
}

/// Calls `camera pose` with `arguments` as the game takes a call of its exposure: read against its registered
/// signature, then run through the console by its name with no line between.
fn call(
  game_loop: Option<&GameLoop<GameState>>,
  camera_manager: &Arc<GameCameraManager>,
  arguments: &Value,
) -> ConsoleReply {
  let mut console: GameConsole = console();
  let values: CommandValues = read_call(&console, arguments).expect("within its bounds");

  run_values(
    &mut console,
    game_loop,
    camera_manager,
    &GameCameraPoseCommand::signature().format_name(),
    &values,
  )
}

/// `camera pose`'s answer: `lines` and the typed `answer` beside them.
fn answer(lines: &[&str], answer: &GameCameraPoseAnswer) -> ConsoleAnswer {
  ConsoleAnswer::answer::<GameCameraPoseCommand>(lines.iter().map(|line| String::from(*line)).collect(), answer)
}

/// The typed answer `answer` carries.
fn read_answer(answer: &ConsoleAnswer) -> GameCameraPoseAnswer {
  serde_json::from_value(answer.value.clone().expect("a typed answer")).expect("camera pose's answer")
}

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

#[test]
fn stands_the_free_camera_from_the_bridges_call_as_from_the_line_paused_or_replaying() {
  let paused: GameLoop<GameState> = start_loop(
    state(),
    LoopSession {
      paused_by: Some(GamePauseReason::DEVELOPER),
      ..LoopSession::default()
    },
  );
  let replaying: GameLoop<GameState> = start_replaying();

  for game in [&paused, &replaying] {
    let by_line: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
    let by_call: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
    let mut line: ConsoleReply = run_line(
      &mut console(),
      Some(game),
      &by_line,
      "camera pose 300 80 -40 300 80 0 free",
    );
    let mut called: ConsoleReply = call(
      Some(game),
      &by_call,
      &json!({ "position": [300, 80, -40], "target": [300, 80, 0], "free": true }),
    );

    assert!(matches!(called, ConsoleReply::Now(_)), "answered at once");

    let now: Instant = Instant::now();

    assert_eq!(wait_line(&mut called), wait_line(&mut line));
    assert_eq!(
      wait_line(&mut called),
      answer(
        &["Free camera at x 300.0 y 80.0 z -40.0; the actor stands where it was"],
        &GameCameraPoseAnswer {
          position: [300.0, 80.0, -40.0],
          target: Some([300.0, 80.0, 0.0]),
          free: true,
          taken: None,
          view: String::from("free"),
        }
      )
    );
    assert_eq!(read_free(&by_call, now), read_free(&by_line, now));
    assert_eq!(
      read_free(&by_call, now).map(|camera| camera.position),
      Some(Vec3::new(300.0, 80.0, -40.0))
    );
  }
}

#[test]
fn stands_the_actor_from_the_bridges_call_as_from_the_line_answered_at_its_tick() {
  let by_line: GameLoop<GameState> = start_loop(state(), LoopSession::default());
  let by_call: GameLoop<GameState> = start_loop(state(), LoopSession::default());
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
  let mut line: ConsoleReply = run_line(
    &mut console(),
    Some(&by_line),
    &camera_manager,
    "camera pose 10 20 30 10 20 40",
  );
  let mut called: ConsoleReply = call(
    Some(&by_call),
    &camera_manager,
    &json!({ "position": [10, 20, 30], "target": [10, 20, 40] }),
  );

  assert!(
    matches!(called, ConsoleReply::Later(_)),
    "answered at the tick taking it"
  );
  let called: ConsoleAnswer = wait_line(&mut called);
  let stood: GameCameraPoseAnswer = read_answer(&called);
  let line: ConsoleAnswer = wait_line(&mut line);

  assert!(stood.taken.is_some(), "the tick taking it is named: {stood:?}");
  assert_eq!(
    called,
    answer(
      &["Actor stood at x 10.0 y 20.0 z 30.0"],
      &GameCameraPoseAnswer {
        position: [10.0, 20.0, 30.0],
        target: Some([10.0, 20.0, 40.0]),
        free: false,
        taken: stood.taken,
        view: String::from("actor"),
      }
    )
  );
  // Two loops each take it at a tick of their own.
  assert_eq!(line.lines, called.lines);
  assert_eq!(
    read_answer(&line),
    GameCameraPoseAnswer {
      taken: read_answer(&line).taken,
      ..stood
    }
  );
  assert_eq!(read_actor(&by_call), read_actor(&by_line));
  assert_eq!(read_actor(&by_call).position, Vec3::new(10.0, 20.0, 30.0));
  assert!(
    !camera_manager.is_free(),
    "the actor's pose leaves the view on the actor"
  );
}

#[test]
fn refuses_the_actors_pose_in_a_replay_and_takes_it_paused_for_the_next_step_from_the_call_as_from_the_line() {
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
  let replaying: GameLoop<GameState> = start_replaying();
  let refused: ConsoleAnswer = wait_line(&mut call(
    Some(&replaying),
    &camera_manager,
    &json!({ "position": [1, 2, 3] }),
  ));

  assert!(refused.is_failed);
  assert!(
    refused.lines[0].starts_with("Not taken: the game replays"),
    "{refused:?}"
  );
  assert_eq!(
    wait_line(&mut run_line(
      &mut console(),
      Some(&replaying),
      &camera_manager,
      "camera pose 1 2 3"
    )),
    refused
  );

  let paused: GameLoop<GameState> = start_loop(state(), LoopSession::default());

  paused
    .pause(GamePauseReason::DEVELOPER)
    .recv_timeout(WAIT)
    .expect("the loop takes the pause");

  let mut called: ConsoleReply = call(Some(&paused), &camera_manager, &json!({ "position": [1, 2, 3] }));

  assert!(matches!(called, ConsoleReply::Now(_)), "answered at once while paused");
  assert_eq!(
    wait_line(&mut called),
    answer(
      &["Actor stood at x 1.0 y 2.0 z 3.0", "Taken once the game steps again"],
      &GameCameraPoseAnswer {
        position: [1.0, 2.0, 3.0],
        target: None,
        free: false,
        taken: None,
        view: String::from("actor"),
      }
    )
  );
}

#[test]
fn answers_a_call_with_no_game_running_that_none_runs() {
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());

  for arguments in [
    json!({ "position": [1, 2, 3] }),
    json!({ "position": [1, 2, 3], "free": true }),
  ] {
    assert_eq!(
      wait_line(&mut call(None, &camera_manager, &arguments)),
      ConsoleAnswer::fail(GameServerLine::NO_GAME),
      "{arguments}"
    );
  }

  assert!(!camera_manager.is_free(), "nothing stood with no game");
}

#[test]
fn reads_a_calls_values_against_its_registered_signature_in_the_models_words() {
  let console: GameConsole = console();
  let read = |values: Value| read_call(&console, &values).map(drop);

  assert_eq!(read(json!({ "position": [1, 2, 3] })), Ok(()));
  assert_eq!(
    read(json!({ "position": [1, 2, 3], "target": [1, 2, 4], "free": true, "fade": true })),
    Ok(())
  );
  assert_eq!(
    read_call(&console, &json!({ "position": [1, 2, 3], "target": null })).map(|values| values.get("target").cloned()),
    Ok(None),
    "a null is a value left out"
  );

  for (values, refusal) in [
    (
      json!({ "position": [100_001, 0, 0] }),
      "position is 100001, past its bounds -100000 to 100000",
    ),
    (
      json!({ "position": [1e39, 0, 0] }),
      "position is 1e39, past its bounds -100000 to 100000",
    ),
    (
      json!({ "position": [1, 2] }),
      "position is three numbers, x y z, not '[1,2]'",
    ),
    (
      json!({ "target": [1, 2, 3] }),
      "camera pose needs its position: camera pose <x> <y> <z> [<tx> <ty> <tz>] [free] [fade]",
    ),
    (
      json!({ "position": [1, 2, 3], "camera": "free" }),
      "camera pose takes no argument camera; it takes position, target, free, fade",
    ),
    (json!([1, 2, 3]), "camera pose's arguments must be an object"),
  ] {
    assert_eq!(read(values.clone()).err().as_deref(), Some(refusal), "{values}");
  }
}

#[test]
fn writes_its_answer_as_its_schema_names_every_field_written_null_where_left_empty() {
  let schema: Value = GameCameraPoseAnswer::create_schema();

  assert_eq!(
    console()
      .list_infos()
      .into_iter()
      .find(|info| info.signature.format_name() == "camera pose")
      .and_then(|info| info.answer),
    Some(schema.clone()),
    "registered with its answer's schema, which the game's description carries"
  );

  let point = |description: &str, kind: Value| {
    json!({
      "type": kind,
      "items": { "type": "number" },
      "minItems": 3,
      "maxItems": 3,
      "description": description
    })
  };

  assert_eq!(
    schema["required"],
    json!(["position", "target", "free", "taken", "view"])
  );
  assert_eq!(schema["additionalProperties"], json!(false));
  assert_eq!(
    schema["properties"]["position"],
    point(
      "Where the camera stands, x y z in metres in engine space",
      json!("array")
    )
  );
  assert_eq!(
    schema["properties"]["target"],
    point(
      "The point it looks at, x y z in metres in engine space; null where it faces as the view faced",
      json!(["array", "null"])
    )
  );
  assert_eq!(schema["properties"]["free"]["type"], json!("boolean"));
  assert_eq!(schema["properties"]["taken"]["type"], json!(["integer", "null"]));
  assert_eq!(schema["properties"]["taken"]["minimum"], json!(0));
  assert_eq!(schema["properties"]["view"]["type"], json!("string"));

  // What it writes is what its schema names.
  let written: Value = serde_json::to_value(GameCameraPoseAnswer {
    position: [1.0, 2.0, 3.0],
    target: None,
    free: false,
    taken: Some(42),
    view: String::from("actor"),
  })
  .expect("written");
  let mut names: Vec<&String> = written.as_object().expect("an object").keys().collect();
  let mut declared: Vec<&String> = schema["properties"].as_object().expect("properties").keys().collect();

  names.sort();
  declared.sort();
  assert_eq!(names, declared);
  assert_eq!(written["target"], Value::Null);
}
