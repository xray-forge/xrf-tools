use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::task::Waker;
use std::time::{Duration, Instant};

use log::{Level, Record};
use serde_json::Value;
use xrf_error::XrfResult;
use xrf_game_console::{ConsoleAnswer, ConsolePending, ConsoleReply};
use xrf_game_loop::{GameLoop, LoopClock, LoopPace, LoopSession, LoopStepTaken, LoopStepper};
use xrf_game_mcp::GameWaitUntil;
use xrf_logging::LogWatches;
use xrf_renderer::RenderCapture;

use crate::console::flight::game_console_asker::GameConsoleAsker;
use crate::console::flight::game_console_flights::GameConsoleFlights;
use crate::console::flight::game_console_ticket::GameConsoleTicket;
use crate::control::game_control::GameControl;
use crate::control::game_control_read::GameControlRead;
use crate::control::game_wait::GameWait;
use crate::control::game_wait_goal::GameWaitGoal;
use crate::control::game_wait_log::GameWaitLog;
use crate::state::game_pause_reason::GamePauseReason;
use crate::state::game_state::GameState;
use crate::tests::fixtures::state;

/// Longer than any of these waits should take, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(5);

#[test]
fn fails_a_capture_by_its_reason_alone() {
  let folder: PathBuf = std::env::temp_dir();
  let (sender, answer): (Sender<XrfResult<RenderCapture>>, Receiver<XrfResult<RenderCapture>>) = mpsc::channel();
  let (_, unanswered): (Sender<XrfResult<RenderCapture>>, Receiver<XrfResult<RenderCapture>>) = mpsc::channel();

  // The renderer gone before it drew a frame.
  drop(sender);

  assert_eq!(
    GameControl::capture(Some(folder.as_path()), answer).err(),
    Some(String::from("the window drew no frame to capture"))
  );
  assert_eq!(
    GameControl::capture(None, unanswered).err(),
    Some(String::from("the game has no folder to write captures to"))
  );
}

/// A running loop over the tests' field of objects.
fn start_loop() -> GameLoop<GameState> {
  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);

  GameLoop::start(
    LoopStepper::new(clock.get_step(), state()),
    clock,
    LoopSession::default(),
  )
  .expect("the loop starts")
}

/// The log as waits watch it, waking nobody.
fn create_log() -> GameWaitLog {
  GameWaitLog {
    watches: Arc::new(LogWatches::default()),
    waker: Waker::noop().clone(),
  }
}

/// Holds `game_loop` for the developer, answering the tick it stands still at.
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

/// A wait for `until` taken now against `game_loop`, given `timeout`.
fn take(until: GameWaitUntil, game_loop: &GameLoop<GameState>, log: &GameWaitLog, timeout: Duration) -> GameWait {
  let goal: GameWaitGoal = GameWaitGoal::of(until, Some(game_loop), log).expect("a goal in bounds");

  GameWait::new(String::from("1"), goal, timeout, Instant::now())
}

/// Polls `wait` against `game_loop` until it answers, as play polls it each frame.
fn poll(wait: &mut GameWait, game_loop: &GameLoop<GameState>) -> Result<Value, String> {
  let deadline: Instant = Instant::now() + WAIT;

  loop {
    if let Some(answer) = wait.check(Some(game_loop), Instant::now()) {
      return answer;
    }

    assert!(Instant::now() < deadline, "the wait never answered");
    std::thread::sleep(Duration::from_millis(1));
  }
}

#[test]
fn answers_a_tick_wait_once_a_frame_reaches_it() {
  let game_loop: GameLoop<GameState> = start_loop();
  let log: GameWaitLog = create_log();
  let paused: u64 = pause(&game_loop);
  let mut wait: GameWait = take(GameWaitUntil::Ticks { ticks: 10 }, &game_loop, &log, WAIT);

  // Stepping toward it, the wait waits.
  game_loop
    .step(GamePauseReason::DEVELOPER, 10)
    .recv_timeout(WAIT)
    .expect("the loop takes the step");

  let met: Value = poll(&mut wait, &game_loop).expect("met");

  // The step holds the loop at the very tick the wait counted to. Its last frame is published a moment before its pace
  // says it stands still there, so the pace met may still be the step's.
  let until: u64 = paused + 10;

  assert_eq!(met["met"], true);
  assert_eq!(met["tick"], until);
  assert!(
    [
      format!("paused at tick {until} by developer"),
      format!("stepping to tick {until}")
    ]
    .contains(&met["pace"].as_str().unwrap_or_default().to_owned()),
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
  let game_loop: GameLoop<GameState> = start_loop();
  let log: GameWaitLog = create_log();
  let paused: u64 = pause(&game_loop);

  for until in [
    GameWaitUntil::Ticks { ticks: 1 },
    GameWaitUntil::Tick { tick: paused + 100 },
  ] {
    let mut wait: GameWait = take(until, &game_loop, &log, WAIT);
    let tick: u64 = wait_goal_tick(&wait);

    assert_eq!(
      wait.check(Some(&game_loop), Instant::now()),
      Some(Err(format!(
        "Not met: the loop is paused at tick {paused}, short of tick {tick}"
      )))
    );
  }

  // A goal the paused loop already reached is met.
  let mut reached: GameWait = take(GameWaitUntil::Tick { tick: paused }, &game_loop, &log, WAIT);

  assert!(
    reached
      .check(Some(&game_loop), Instant::now())
      .is_some_and(|answer| answer.is_ok())
  );
}

/// The tick `wait` waits for.
fn wait_goal_tick(wait: &GameWait) -> u64 {
  match wait.goal {
    GameWaitGoal::Tick(tick) => tick,
    _ => panic!("not a tick goal"),
  }
}

#[test]
fn waits_for_the_step_its_own_console_line_runs_while_paused() {
  let game_loop: GameLoop<GameState> = start_loop();
  let log: GameWaitLog = create_log();
  let paused: u64 = pause(&game_loop);
  let mut wait: GameWait = take(GameWaitUntil::Ticks { ticks: 3 }, &game_loop, &log, WAIT);

  // Its line run but unanswered: the loop has not taken the step yet, and the wait does not judge it short.
  wait.console = Some(GameConsoleTicket(0));

  assert_eq!(wait.check(Some(&game_loop), Instant::now()), None);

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
  let game_loop: GameLoop<GameState> = start_loop();
  let log: GameWaitLog = create_log();
  let paused: u64 = pause(&game_loop);
  let mut wait: GameWait = take(GameWaitUntil::Tick { tick: paused }, &game_loop, &log, WAIT);

  // Met at once, but its line is unheard: held.
  wait.console = Some(GameConsoleTicket(0));

  assert_eq!(wait.check(Some(&game_loop), Instant::now()), None);
  assert_eq!(
    wait.hear_console(ConsoleAnswer::succeed(vec![String::from("done")])),
    None
  );

  let met: Value = wait
    .check(Some(&game_loop), Instant::now())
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

  unheard.console = Some(GameConsoleTicket(1));

  assert_eq!(
    unheard.check(Some(&game_loop), Instant::now() + Duration::from_millis(60)),
    Some(Err(String::from("Met, but its console line gave no answer in 0.05 s")))
  );
}

#[test]
fn forgets_an_agents_console_answer_nobody_will_take_whether_it_came_or_not() {
  let mut flights: GameConsoleFlights = GameConsoleFlights::default();
  let came: GameConsoleTicket = flights.begin(
    "status",
    ConsoleReply::Now(ConsoleAnswer::succeed(vec![String::from("Tick 4")])),
    GameConsoleAsker::Agent,
  );
  let (reply, answer) = mpsc::channel::<ConsoleAnswer>();
  let later: GameConsoleTicket = flights.begin(
    "alife_status",
    ConsoleReply::Later(ConsolePending::new(answer, |answer| answer)),
    GameConsoleAsker::Agent,
  );

  assert_eq!(flights.count_answered(), 1);
  flights.forget_answer(came);
  flights.forget_answer(later);
  reply
    .send(ConsoleAnswer::succeed(vec![String::from("late")]))
    .expect("sent");
  flights.settle();

  assert_eq!(flights.count_answered(), 0, "neither answer waits for good");
  assert_eq!(flights.take_answer(later), None);
}

#[test]
fn fails_a_wait_at_its_timeout_naming_the_tick() {
  let game_loop: GameLoop<GameState> = start_loop();
  let log: GameWaitLog = create_log();
  let mut wait: GameWait = take(
    GameWaitUntil::Tick { tick: u64::MAX },
    &game_loop,
    &log,
    Duration::from_millis(50),
  );
  let taken: Instant = Instant::now();

  assert_eq!(wait.check(Some(&game_loop), taken), None, "within its time it waits");

  let failed: String = wait
    .check(Some(&game_loop), taken + Duration::from_millis(60))
    .expect("answered at its timeout")
    .expect_err("not met");

  assert!(
    failed.starts_with("Not met in 0.05 s: the loop stands at tick "),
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
    none.check(None, taken + Duration::from_millis(60)),
    Some(Err(String::from("Not met in 0.05 s: no game loop runs yet")))
  );
}

#[test]
fn answers_a_log_wait_with_a_line_logged_after_it_never_a_console_lines_echo() {
  let game_loop: GameLoop<GameState> = start_loop();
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
    wait.check(Some(&game_loop), Instant::now()),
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
    wait.check(Some(&game_loop), Instant::now()),
    None,
    "an echo meets nothing"
  );

  see(LOOP_TARGET, Level::Info, "Game loop paused at tick 9 by developer");

  let met: Value = wait
    .check(Some(&game_loop), Instant::now())
    .expect("met at once")
    .expect("met");

  assert_eq!(met["line"]["message"], "Game loop paused at tick 9 by developer");
  assert_eq!(met["line"]["target"], LOOP_TARGET);
  assert_eq!(met["line"]["level"], "INFO");
}

/// The target the game loop logs its pauses under.
const LOOP_TARGET: &str = "xrf_game_loop::thread::game_loop";

#[test]
fn refuses_a_tick_goal_while_no_loop_runs_and_fails_a_wait_whose_console_line_was_refused() {
  let log: GameWaitLog = create_log();

  assert_eq!(
    GameWaitGoal::of(GameWaitUntil::Ticks { ticks: 3 }, None, &log).err(),
    Some(String::from(GameControlRead::OPENING))
  );

  let game_loop: GameLoop<GameState> = start_loop();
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
