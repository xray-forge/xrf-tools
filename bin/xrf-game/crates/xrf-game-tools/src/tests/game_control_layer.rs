use std::convert;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::task::Waker;
use std::time::{Duration, Instant};

use log::{Level, Record};
use serde_json::Value;
use xrf_game_command::CommandKind;
use xrf_game_console::{ConsoleAnswer, ConsoleReply, Pending};
use xrf_game_loop::{GameLoop, LoopPace, LoopSession, LoopStepTaken};
use xrf_game_presentation::{
  GameConsoleFlights, GameConsoleRequestId, GameConsoleSource, GameLevelStreamingState, GameScreenshotAnswer,
  GameScreenshotKind, GameScreenshotPlace, GameStreamedLevel,
};
use xrf_game_server::GameFlowStage;
use xrf_game_state::fixtures::fixture_states::{start_loop, state};
use xrf_game_state::{GamePauseReason, GameState};
use xrf_game_wire::{GameCaptureMode, GameRequestKind, GameResponse, GameWaitFlow, GameWaitUntil};
use xrf_logging::LogWatches;

use crate::control::game_control_layer::GameControlLayer;
use crate::control::game_wait::GameWait;
use crate::control::game_wait_goal::GameWaitGoal;
use crate::control::game_wait_log::GameWaitLog;
use crate::control::read::game_read_line::GameReadLine;
use crate::screenshot::file::game_screenshot_directories::GameScreenshotDirectories;
use crate::screenshot::game_screenshot_writer::GameScreenshotWriter;
use crate::tests::fixtures::{GameScreenshotJobFixture, screenshot_copy, screenshot_job, temporary_directory};

/// Upper bound for every wait, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(5);

/// Polls capture `pending` until answered, as play does each frame, returning it as request `1`.
fn poll_capture(pending: &mut Pending<Result<Value, String>>) -> GameResponse {
  let deadline: Instant = Instant::now() + WAIT;

  loop {
    match pending
      .try_take(Instant::now())
      .map(|answer| answer.and_then(|answer| answer))
    {
      Some(Ok(result)) => return GameResponse::succeed("1", result),
      Some(Err(reason)) => return GameResponse::fail("1", reason),
      None => {}
    }

    assert!(Instant::now() < deadline, "the capture never answered");
    std::thread::sleep(Duration::from_millis(1));
  }
}

#[test]
fn answers_a_capture_only_once_its_file_is_written_with_its_mode_by_the_readings_rules() {
  let directory: PathBuf = temporary_directory("control-capture");
  let writer: GameScreenshotWriter = GameScreenshotWriter::start(
    GameScreenshotDirectories {
      screenshots: None,
      captures: Some(directory.clone()),
    },
    Waker::noop().clone(),
  )
  .expect("the writer's thread starts");
  let kind: GameScreenshotKind = GameControlLayer::get_capture_kind(GameCaptureMode::default());
  let GameScreenshotJobFixture { job, frame, answer } = screenshot_job(kind, GameScreenshotPlace::Captures);
  let mut pending: Pending<Result<Value, String>> = GameControlLayer::follow_capture(answer);

  writer.write(job);

  assert_eq!(kind, GameScreenshotKind::Tools, "the presented frame unless asked");
  assert_eq!(
    pending.try_take(Instant::now()),
    None,
    "unanswered while the frame is not drawn"
  );
  assert!(!directory.exists(), "nothing written yet");

  frame.send(Ok(screenshot_copy(4, 3))).expect("the writer waits for it");

  let response: Value = serde_json::to_value(poll_capture(&mut pending)).expect("JSON");
  let result: &Value = &response["result"];
  let path: PathBuf = PathBuf::from(result["path"].as_str().expect("a path"));

  assert!(path.is_file(), "written once answered: {response}");
  assert!(path.starts_with(&directory) && path.ends_with("capture_2026-11-30_14-03-22_(zaton).png"));
  assert_eq!(result["widthPx"], 4);
  assert_eq!(result["heightPx"], 3);
  assert_eq!(result["sizeBytes"], xrf_fs::metadata(&path).expect("the file").len());
  assert_eq!(result["metadata"]["kind"], "tools");
  assert_eq!(result["metadata"]["isDeveloperLayerShown"], true);
  // Nothing omitted: a value not known is present and null, and its absence named.
  assert!(result["metadata"]["drawnWidthPx"].is_null());
  assert!(
    result["metadata"]
      .as_object()
      .is_some_and(|metadata| metadata.contains_key("drawnWidthPx")),
    "{response}"
  );
  assert_eq!(
    result["metadata"]["frameReportAbsent"],
    "the renderer reported no frame yet"
  );
  assert_eq!(
    GameControlLayer::get_capture_kind(GameCaptureMode::Clean),
    GameScreenshotKind::Clean
  );

  drop(writer);
  let _ = xrf_fs::remove_dir_all(&directory);
}

#[test]
fn fails_a_capture_by_its_reason_alone() {
  let (reply, answer): (Sender<GameScreenshotAnswer>, Receiver<GameScreenshotAnswer>) = mpsc::channel();

  reply
    .send(Err(String::from("the window drew no frame to take in 10 s")))
    .expect("sent");

  assert_eq!(
    serde_json::to_value(poll_capture(&mut GameControlLayer::follow_capture(answer))).expect("JSON")["error"],
    "the window drew no frame to take in 10 s"
  );

  // The writer gone before it answered.
  let (reply, answer): (Sender<GameScreenshotAnswer>, Receiver<GameScreenshotAnswer>) = mpsc::channel();

  drop(reply);

  assert_eq!(
    serde_json::to_value(poll_capture(&mut GameControlLayer::follow_capture(answer))).expect("JSON")["error"],
    "the screenshot writer stopped before it answered"
  );
}

/// Creates the wait log, waking nobody.
fn create_log() -> GameWaitLog {
  GameWaitLog {
    watches: Arc::new(LogWatches::default()),
    waker: Waker::noop().clone(),
  }
}

/// Pauses `game_loop` for the developer and returns the tick it holds at.
fn pause(game_loop: &GameLoop<GameState>) -> u64 {
  match game_loop
    .pause(GamePauseReason::DEVELOPER)
    .recv_timeout(WAIT)
    .expect("the loop takes the pause")
    .pace
  {
    LoopPace::Paused { tick, .. } => tick,
    pace => panic!("a pause left the loop {pace}"),
  }
}

/// Takes a wait for `until` now against `game_loop` with `timeout`.
fn take(until: GameWaitUntil, game_loop: &GameLoop<GameState>, log: &GameWaitLog, timeout: Duration) -> GameWait {
  let goal: GameWaitGoal = GameWaitGoal::of(until, Some(game_loop), log).expect("a goal in bounds");

  GameWait::new(String::from("1"), goal, timeout, Instant::now())
}

/// Polls `wait` against `game_loop` until it answers, as play does each frame.
fn poll(wait: &mut GameWait, game_loop: &GameLoop<GameState>) -> Result<Value, String> {
  let deadline: Instant = Instant::now() + WAIT;

  loop {
    if let Some(answer) = wait.check(GameFlowStage::Playing, &[], Some(game_loop), Instant::now()) {
      return answer;
    }

    assert!(Instant::now() < deadline, "the wait never answered");
    std::thread::sleep(Duration::from_millis(1));
  }
}

#[test]
fn answers_a_tick_wait_once_a_frame_reaches_it() {
  let game_loop: GameLoop<GameState> = start_loop(state(), LoopSession::default());
  let log: GameWaitLog = create_log();
  let paused: u64 = pause(&game_loop);
  let mut wait: GameWait = take(GameWaitUntil::Ticks { ticks: 10 }, &game_loop, &log, WAIT);

  // Stepping toward it, the wait waits.
  game_loop
    .step(GamePauseReason::DEVELOPER, 10)
    .recv_timeout(WAIT)
    .expect("the loop takes the step");

  let met: Value = poll(&mut wait, &game_loop).expect("met");

  // The step holds the loop at the very tick the wait counted to. Its last frame is published a moment before its
  // simulation state says it stands still there, so the simulation state met may still be the step's.
  let until: u64 = paused + 10;

  assert_eq!(met["met"], true);
  assert_eq!(met["tick"], until);
  assert!(
    [
      format!("paused at tick {until} by developer"),
      format!("stepping to tick {until}")
    ]
    .contains(&met["simState"].as_str().unwrap_or_default().to_owned()),
    "{met}"
  );
  assert!(met["timeOfDay"].as_str().is_some_and(|time| time.len() == 5), "{met}");
  assert!(
    met["line"].is_null() && met["console"].is_null(),
    "present, null: {met}"
  );
}

#[test]
fn fails_a_tick_wait_at_once_while_paused() {
  let game_loop: GameLoop<GameState> = start_loop(state(), LoopSession::default());
  let log: GameWaitLog = create_log();
  let paused: u64 = pause(&game_loop);

  for until in [
    GameWaitUntil::Ticks { ticks: 1 },
    GameWaitUntil::Tick { tick: paused + 100 },
  ] {
    let mut wait: GameWait = take(until, &game_loop, &log, WAIT);
    let tick: u64 = wait_goal_tick(&wait);

    assert_eq!(
      wait.check(GameFlowStage::Playing, &[], Some(&game_loop), Instant::now()),
      Some(Err(format!(
        "Not met: the loop is paused at tick {paused}, short of tick {tick}"
      )))
    );
  }

  // A goal the paused loop already reached is met.
  let mut reached: GameWait = take(GameWaitUntil::Tick { tick: paused }, &game_loop, &log, WAIT);

  assert!(
    reached
      .check(GameFlowStage::Playing, &[], Some(&game_loop), Instant::now())
      .is_some_and(|answer| answer.is_ok())
  );
}

/// Returns the tick `wait` waits for.
fn wait_goal_tick(wait: &GameWait) -> u64 {
  match wait.goal {
    GameWaitGoal::Tick(tick) => tick,
    _ => panic!("not a tick goal"),
  }
}

#[test]
fn waits_for_the_step_its_own_console_line_runs_while_paused() {
  let game_loop: GameLoop<GameState> = start_loop(state(), LoopSession::default());
  let log: GameWaitLog = create_log();
  let paused: u64 = pause(&game_loop);
  let mut wait: GameWait = take(GameWaitUntil::Ticks { ticks: 3 }, &game_loop, &log, WAIT);

  // Its line run but unanswered: the loop has not taken the step yet, and the wait does not judge it short.
  wait.console = Some(GameConsoleRequestId(0));

  assert_eq!(
    wait.check(GameFlowStage::Playing, &[], Some(&game_loop), Instant::now()),
    None
  );

  let taken: LoopStepTaken = game_loop
    .step(GamePauseReason::DEVELOPER, 3)
    .recv_timeout(WAIT)
    .expect("the loop takes the step");

  assert_eq!(
    wait.hear_console(ConsoleAnswer::succeed(vec![format!(
      "Steps 3 ticks from tick {paused}, pausing at {}",
      taken.until
    )])),
    None
  );
  assert_eq!(poll(&mut wait, &game_loop).expect("met")["tick"], paused + 3);
}

#[test]
fn holds_a_met_goal_until_its_console_line_answers_so_the_answer_carries_it() {
  let game_loop: GameLoop<GameState> = start_loop(state(), LoopSession::default());
  let log: GameWaitLog = create_log();
  let paused: u64 = pause(&game_loop);
  let mut wait: GameWait = take(GameWaitUntil::Tick { tick: paused }, &game_loop, &log, WAIT);

  // Met at once, but its line is unheard: held.
  wait.console = Some(GameConsoleRequestId(0));

  assert_eq!(
    wait.check(GameFlowStage::Playing, &[], Some(&game_loop), Instant::now()),
    None
  );
  assert_eq!(
    wait.hear_console(ConsoleAnswer::succeed(vec![String::from("done")])),
    None
  );

  let met: Value = wait
    .check(GameFlowStage::Playing, &[], Some(&game_loop), Instant::now())
    .expect("answered once heard")
    .expect("met");

  assert_eq!(met["console"], serde_json::json!(["done"]));

  // A line never heard fails the met wait at its timeout, saying so.
  let mut unheard: GameWait = take(
    GameWaitUntil::Tick { tick: paused },
    &game_loop,
    &log,
    Duration::from_millis(50),
  );

  unheard.console = Some(GameConsoleRequestId(1));

  assert_eq!(
    unheard.check(
      GameFlowStage::Playing,
      &[],
      Some(&game_loop),
      Instant::now() + Duration::from_millis(60)
    ),
    Some(Err(String::from("Met, but its console line gave no answer in 0.05 s")))
  );
}

#[test]
fn forgets_an_agents_console_answer_nobody_will_take_whether_it_came_or_not() {
  let mut flights: GameConsoleFlights = GameConsoleFlights::default();
  let now: Instant = Instant::now();
  let came: GameConsoleRequestId = flights.begin(
    "status",
    ConsoleReply::Now(ConsoleAnswer::succeed(vec![String::from("Tick 4")])),
    GameConsoleSource::Agent,
    now,
  );
  let (reply, answer) = mpsc::channel::<ConsoleAnswer>();
  let later: GameConsoleRequestId = flights.begin(
    "alife status",
    ConsoleReply::later(answer, convert::identity),
    GameConsoleSource::Agent,
    now,
  );

  assert_eq!(flights.count_answered(), 1);
  flights.forget_answer(came);
  flights.forget_answer(later);
  reply
    .send(ConsoleAnswer::succeed(vec![String::from("late")]))
    .expect("sent");
  flights.settle(now);

  assert_eq!(flights.count_answered(), 0, "neither answer waits for good");
  assert_eq!(flights.take_answer(later), None);
}

#[test]
fn fails_a_wait_at_its_timeout_naming_the_tick() {
  let game_loop: GameLoop<GameState> = start_loop(state(), LoopSession::default());
  let log: GameWaitLog = create_log();
  let mut wait: GameWait = take(
    GameWaitUntil::Tick { tick: u64::MAX },
    &game_loop,
    &log,
    Duration::from_millis(50),
  );
  let taken: Instant = Instant::now();

  assert_eq!(
    wait.check(GameFlowStage::Playing, &[], Some(&game_loop), taken),
    None,
    "within its time it waits"
  );

  let failed: String = wait
    .check(
      GameFlowStage::Playing,
      &[],
      Some(&game_loop),
      taken + Duration::from_millis(60),
    )
    .expect("answered at its timeout")
    .expect_err("not met");

  assert!(
    failed.starts_with("Not met in 0.05 s: the flow stands at playing, the loop at tick "),
    "{failed}"
  );
  assert!(failed.ends_with(", running"), "{failed}");

  // A log wait with no game times out naming that none runs.
  let mut none: GameWait = GameWait::new(
    String::from("2"),
    GameWaitGoal::of(
      GameWaitUntil::Log {
        text: String::from("never"),
      },
      None,
      &log,
    )
    .expect("a log goal needs no loop"),
    Duration::from_millis(50),
    taken,
  );

  assert_eq!(
    none.check(GameFlowStage::Menu, &[], None, taken + Duration::from_millis(60)),
    Some(Err(String::from(
      "Not met in 0.05 s: the flow stands at menu, no game loop runs"
    )))
  );
}

// A level wait is met once a level the view holds, named in any case, stands at its state or past it: a level shown
// ready stands loaded too.
#[test]
fn meets_a_level_wait_once_the_level_stands_there_or_past_it() {
  let log: GameWaitLog = create_log();
  let taken: Instant = Instant::now();
  let level = |name: &str, state: GameLevelStreamingState| GameStreamedLevel {
    name: String::from(name),
    state,
  };
  let wait = |until: GameWaitUntil| {
    GameWait::new(
      String::from("1"),
      GameWaitGoal::of(until, None, &log).expect("a level goal needs no loop"),
      Duration::from_millis(50),
      taken,
    )
  };
  let mut loaded: GameWait = wait(GameWaitUntil::LevelLoaded {
    level: String::from("Jupiter"),
  });
  let mut active: GameWait = wait(GameWaitUntil::LevelActive {
    level: String::from("jupiter"),
  });
  let streaming: [GameStreamedLevel; 2] = [
    level("zaton", GameLevelStreamingState::Active),
    level("jupiter", GameLevelStreamingState::Loading),
  ];
  let kept: [GameStreamedLevel; 2] = [
    level("zaton", GameLevelStreamingState::Active),
    level("jupiter", GameLevelStreamingState::Loaded),
  ];

  assert_eq!(loaded.check(GameFlowStage::Playing, &streaming, None, taken), None);
  assert!(matches!(
    loaded.check(GameFlowStage::Playing, &kept, None, taken),
    Some(Ok(_))
  ));
  assert_eq!(
    active.check(GameFlowStage::Playing, &kept, None, taken),
    None,
    "kept, it is not shown"
  );
  assert!(matches!(
    active.check(
      GameFlowStage::Playing,
      &[level("jupiter", GameLevelStreamingState::Active)],
      None,
      taken
    ),
    Some(Ok(_))
  ));
  assert_eq!(
    active.goal.describe(),
    "the level jupiter active",
    "named in its failure as asked"
  );
}

#[test]
fn meets_a_flow_wait_once_the_flow_stands_there_and_its_line_answered() {
  let log: GameWaitLog = create_log();
  let taken: Instant = Instant::now();
  let goal: GameWaitGoal = GameWaitGoal::of(
    GameWaitUntil::Flow {
      flow: GameWaitFlow::Playing,
    },
    None,
    &log,
  )
  .expect("a flow goal needs no loop");
  let mut wait: GameWait = GameWait::new(String::from("1"), goal, Duration::from_millis(50), taken);

  wait.console = Some(GameConsoleRequestId(1));

  assert_eq!(
    wait.check(GameFlowStage::Loading, &[], None, taken),
    None,
    "loading, it waits"
  );
  assert_eq!(
    wait.check(GameFlowStage::Playing, &[], None, taken),
    None,
    "its line unanswered, it waits"
  );
  assert_eq!(
    wait.hear_console(ConsoleAnswer::succeed(vec![String::from("Starting")])),
    None
  );

  let met: Value = wait
    .check(GameFlowStage::Playing, &[], None, taken)
    .expect("met")
    .expect("met");

  assert_eq!(met["flow"], "playing");
  assert_eq!(met["tick"], Value::Null, "no loop, no tick");
  assert_eq!(met["console"][0], "Starting");

  let mut stopped: GameWait = GameWait::new(
    String::from("2"),
    GameWaitGoal::of(
      GameWaitUntil::Flow {
        flow: GameWaitFlow::Playing,
      },
      None,
      &log,
    )
    .expect("a flow goal needs no loop"),
    Duration::from_millis(50),
    taken,
  );

  assert_eq!(
    stopped.check(GameFlowStage::Menu, &[], None, taken + Duration::from_millis(60)),
    Some(Err(String::from(
      "Not met in 0.05 s: the flow stands at menu, no game loop runs"
    )))
  );
}

#[test]
fn answers_a_log_wait_with_a_line_logged_after_it_never_a_console_lines_echo() {
  let game_loop: GameLoop<GameState> = start_loop(state(), LoopSession::default());
  let log: GameWaitLog = create_log();
  let see = |target: &str, level: Level, message: &str| {
    log.watches.see(
      &Record::builder()
        .level(level)
        .target(target)
        .args(format_args!("{message}"))
        .build(),
    );
  };

  see(LOOP_TARGET, Level::Info, "Game loop paused at tick 4 by developer");

  let mut wait: GameWait = take(
    GameWaitUntil::Log {
      text: String::from("pause"),
    },
    &game_loop,
    &log,
    WAIT,
  );

  assert_eq!(
    wait.check(GameFlowStage::Playing, &[], Some(&game_loop), Instant::now()),
    None,
    "logged before it was armed"
  );

  // The echo of the wait's own line, which holds its text, and of any other line, tells nothing of the game.
  see(
    GameConsoleFlights::LINE_TARGET,
    Level::Debug,
    "Console line from the bridge: pause",
  );
  see(
    GameConsoleFlights::LINE_TARGET,
    Level::Debug,
    "Console line from a key: pause",
  );

  assert_eq!(
    wait.check(GameFlowStage::Playing, &[], Some(&game_loop), Instant::now()),
    None,
    "an echo meets nothing"
  );

  see(LOOP_TARGET, Level::Info, "Game loop paused at tick 9 by developer");

  let met: Value = wait
    .check(GameFlowStage::Playing, &[], Some(&game_loop), Instant::now())
    .expect("met at once")
    .expect("met");

  assert_eq!(met["line"]["message"], "Game loop paused at tick 9 by developer");
  assert_eq!(met["line"]["target"], LOOP_TARGET);
  assert_eq!(met["line"]["level"], "INFO");
}

/// Log target of game loop pauses.
const LOOP_TARGET: &str = "xrf_game_loop::thread::game_loop";

#[test]
fn refuses_a_tick_goal_while_no_loop_runs_and_fails_a_wait_whose_console_line_was_refused() {
  let log: GameWaitLog = create_log();

  assert_eq!(
    GameWaitGoal::of(GameWaitUntil::Ticks { ticks: 3 }, None, &log).err(),
    Some(String::from(GameReadLine::NO_LOOP))
  );

  let game_loop: GameLoop<GameState> = start_loop(state(), LoopSession::default());
  let mut wait: GameWait = take(GameWaitUntil::Ticks { ticks: 100 }, &game_loop, &log, WAIT);

  assert_eq!(
    wait.hear_console(ConsoleAnswer::fail("No command or variable is named 'stpe'")),
    Some(String::from(
      "The console line was refused: No command or variable is named 'stpe'"
    ))
  );
  assert_eq!(
    wait.hear_console(ConsoleAnswer::succeed(vec![String::from("Steps 1 tick")])),
    None
  );
  assert_eq!(wait.console_lines, Some(vec![String::from("Steps 1 tick")]));
}

/// A console line the command model takes whole, its rest of a line at its longest, crosses the wire too; the game
/// holds the two, since the wire names no model.
#[test]
fn carries_a_console_line_as_long_as_the_command_model_takes() {
  let line: String = "x".repeat(CommandKind::LONGEST_REST);

  assert_eq!(GameRequestKind::Console { line }.check(), None);
}
