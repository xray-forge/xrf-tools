//! Console lines in flight: shown in the order entered, answered at their deadline, logged once, toasted, and followed
//! while paused to a late refusal.

use std::path::PathBuf;
use std::sync::{Mutex, PoisonError, mpsc};
use std::time::{Duration, Instant};

use log::{LevelFilter, Log, Metadata, Record};
use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_loop::LoopSession;
use xrf_game_overlay::OverlayToast;
use xrf_game_server::fixtures::fixture_server::{WAIT, wait_line};
use xrf_game_server::{GameFollowedLine, GameServerEffect};

use crate::console::flight::game_console_flights::GameConsoleFlights;
use crate::console::flight::game_console_request_id::GameConsoleRequestId;
use crate::console::flight::game_console_shown::GameConsoleShown;
use crate::console::flight::game_console_source::GameConsoleSource;
use crate::screenshot::game_screenshot_saved::GameScreenshotSaved;
use crate::tests::fixtures::Played;

#[test]
fn answers_a_line_the_game_never_answers_at_its_deadline_and_shows_the_lines_after_it() {
  let mut flights: GameConsoleFlights = GameConsoleFlights::default();
  // Kept, so the line's reply can still come: a live loop that hangs.
  let (_stuck, stuck_reply) = mpsc::channel::<u32>();
  let now: Instant = Instant::now();

  flights.begin(
    "status",
    ConsoleReply::later(stuck_reply, |_| ConsoleAnswer::default()),
    GameConsoleSource::Agent,
    now,
  );
  flights.begin(
    "panel",
    ConsoleReply::Now(ConsoleAnswer::succeed(vec![String::from("Panels: none open")])),
    GameConsoleSource::Drawer,
    now,
  );
  flights.settle(now + GameConsoleFlights::ANSWER_DEADLINE - Duration::from_millis(1));

  assert!(
    flights.take_shown().is_empty(),
    "the quick line waits behind the slow one"
  );

  flights.settle(now + GameConsoleFlights::ANSWER_DEADLINE);

  let late: ConsoleAnswer = ConsoleAnswer::fail("No answer came in 20 s: the game did not answer the line");

  assert_eq!(
    flights.take_shown(),
    vec![
      GameConsoleShown {
        text: String::from("status"),
        source: GameConsoleSource::Agent,
        answer: late.clone(),
      },
      GameConsoleShown {
        text: String::from("panel"),
        source: GameConsoleSource::Drawer,
        answer: ConsoleAnswer::succeed(vec![String::from("Panels: none open")]),
      },
    ]
  );
  // An agent hears the same, short of the bridge's own wait.
  assert_eq!(flights.take_answer(GameConsoleRequestId(0)), Some(late));
}

#[test]
fn toasts_the_answer_of_a_line_the_tools_ran_alone() {
  let now: Instant = Instant::now();
  let shown = |source: GameConsoleSource, answer: ConsoleAnswer| GameConsoleShown {
    text: String::from("render.texture_lod 9"),
    source,
    answer,
  };
  let refused: GameConsoleShown = shown(
    GameConsoleSource::Tools,
    ConsoleAnswer::fail("render.texture_lod left as it is: at most 4"),
  );

  assert_eq!(
    refused.create_toast(now),
    Some(OverlayToast {
      line: String::from("render.texture_lod left as it is: at most 4"),
      is_failed: true,
      at: now,
    })
  );
  assert_eq!(
    shown(GameConsoleSource::Tools, ConsoleAnswer::succeed(Vec::new()))
      .create_toast(now)
      .map(|toast| toast.line),
    Some(String::from("render.texture_lod 9")),
    "the line itself where the answer says nothing"
  );
  assert_eq!(
    shown(
      GameConsoleSource::Key,
      ConsoleAnswer::succeed(vec![String::from("tools on")])
    )
    .create_toast(now),
    None,
    "the tools' key's own line: the menu bar showing or going says it"
  );
  assert!(
    shown(GameConsoleSource::Key, ConsoleAnswer::fail("no"))
      .create_toast(now)
      .is_some_and(|toast| toast.is_failed),
    "unless it failed"
  );
  assert_eq!(
    shown(
      GameConsoleSource::Screenshot,
      ConsoleAnswer::succeed(
        GameScreenshotSaved {
          path: PathBuf::from("screenshots").join("ss_2026-11-30_14-03-22_(zaton).png"),
          width_px: 3840,
          height_px: 2160,
          size_bytes: 14_123_456,
          metadata: serde_json::Value::Null,
        }
        .describe()
      )
    )
    .create_toast(now)
    .map(|toast| toast.line),
    Some(String::from("Screenshot saved: ss_2026-11-30_14-03-22_(zaton).png")),
    "the screenshot key's saved picture shows nowhere else"
  );
  assert_eq!(
    shown(GameConsoleSource::Drawer, ConsoleAnswer::fail("no")).create_toast(now),
    None
  );
  assert_eq!(
    shown(GameConsoleSource::Agent, ConsoleAnswer::fail("no")).create_toast(now),
    None
  );
}

#[test]
fn shows_lines_in_the_order_entered_and_hands_an_agent_its_answer_as_it_comes() {
  let mut flights: GameConsoleFlights = GameConsoleFlights::default();
  let (slow, slow_reply) = mpsc::channel::<u32>();
  let (agent, agent_reply) = mpsc::channel::<u32>();
  let describe = |number: u32| ConsoleAnswer::succeed(vec![format!("{number} came")]);
  let now: Instant = Instant::now();

  flights.begin(
    "slow",
    ConsoleReply::later(slow_reply, describe),
    GameConsoleSource::Drawer,
    now,
  );

  let quick: GameConsoleRequestId = flights.begin(
    "quick",
    ConsoleReply::Now(ConsoleAnswer::succeed(vec![String::from("at once")])),
    GameConsoleSource::Agent,
    now,
  );
  let later: GameConsoleRequestId = flights.begin(
    "agent",
    ConsoleReply::later(agent_reply, describe),
    GameConsoleSource::Agent,
    now,
  );

  // The quick line waits behind the slow one in the drawer, but its agent has its answer already, once.
  assert!(flights.take_shown().is_empty());
  assert_eq!(
    flights.take_answer(quick),
    Some(ConsoleAnswer::succeed(vec![String::from("at once")]))
  );
  assert_eq!(flights.take_answer(quick), None);

  agent.send(9).expect("awaited");
  flights.settle(now);

  assert_eq!(
    flights.take_answer(later),
    Some(ConsoleAnswer::succeed(vec![String::from("9 came")]))
  );
  assert!(flights.take_shown().is_empty());

  // A reply that can never come answers so, and lets every line behind it show.
  drop(slow);
  flights.settle(now);

  let shown = |text: &str, source: GameConsoleSource, answer: ConsoleAnswer| GameConsoleShown {
    text: String::from(text),
    source,
    answer,
  };

  assert_eq!(
    flights.take_shown(),
    vec![
      shown(
        "slow",
        GameConsoleSource::Drawer,
        ConsoleAnswer::fail(ConsoleReply::LOST)
      ),
      shown(
        "quick",
        GameConsoleSource::Agent,
        ConsoleAnswer::succeed(vec![String::from("at once")])
      ),
      shown(
        "agent",
        GameConsoleSource::Agent,
        ConsoleAnswer::succeed(vec![String::from("9 came")])
      ),
    ]
  );
}

/// Logger keeping records as `target: message` for tests, installed once per process.
struct KeptLog(Mutex<Vec<String>>);

impl KeptLog {
  /// Installs the logger when none is installed, letting debug records through, and returns it.
  fn install() -> &'static Self {
    // Another test may have installed it first; either way it is this one.
    let _ = log::set_logger(&KEPT_LOG);
    log::set_max_level(LevelFilter::Debug);

    &KEPT_LOG
  }

  /// Returns the kept records containing `part`.
  fn find(&self, part: &str) -> Vec<String> {
    self
      .0
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .iter()
      .filter(|record| record.contains(part))
      .cloned()
      .collect()
  }
}

impl Log for KeptLog {
  fn enabled(&self, _: &Metadata<'_>) -> bool {
    true
  }

  fn log(&self, record: &Record<'_>) {
    self
      .0
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .push(format!("{}: {}", record.target(), record.args()));
  }

  fn flush(&self) {}
}

static KEPT_LOG: KeptLog = KeptLog(Mutex::new(Vec::new()));

#[test]
fn logs_each_line_run_once_with_who_ran_it_and_not_its_answer() {
  let log: &KeptLog = KeptLog::install();
  let mut flights: GameConsoleFlights = GameConsoleFlights::default();
  let answer = || ConsoleReply::Now(ConsoleAnswer::succeed(vec![String::from("an answer kept unlogged")]));
  let now: Instant = Instant::now();

  flights.begin("pause on 4f1c", answer(), GameConsoleSource::Key, now);
  flights.begin("step 7 4f1c", answer(), GameConsoleSource::Agent, now);
  flights.begin("tools on 4f1c", answer(), GameConsoleSource::Tools, now);
  flights.begin(
    &format!("panel {} 4f1c", "x".repeat(2_000)),
    answer(),
    GameConsoleSource::Drawer,
    now,
  );

  let logged: Vec<String> = log.find("4f1c");

  assert_eq!(
    logged[..3],
    [
      "xrf_game::console::line: Console line from a key: pause on 4f1c",
      "xrf_game::console::line: Console line from the bridge: step 7 4f1c",
      "xrf_game::console::line: Console line from the tools: tools on 4f1c",
    ]
  );
  assert!(log.find("an answer kept unlogged").is_empty());

  // A long line is logged cut to its first thousand characters, its tail and the mark beyond them dropped.
  assert_eq!(logged.len(), 3);
  assert_eq!(
    log
      .find("Console line from the drawer: panel xxx")
      .first()
      .map(String::len),
    Some("xrf_game::console::line: Console line from the drawer: panel ".len() + 994 + " ...".len())
  );
}

/// Creates a console over a running game, paused and still.
fn paused() -> Played {
  let mut played: Played = Played::running(LoopSession::default());

  played.server.wait_frame();
  wait_line(&mut played.ask("pause on"));
  played.server.wait_still();

  played
}

/// Runs `line` from `source` as play does, following what it asks to follow, and takes it as shown, answered as sent.
fn enter(played: &mut Played, flights: &mut GameConsoleFlights, (line, source): (&str, GameConsoleSource)) {
  let reply: ConsoleReply = played.ask(line);

  for effect in played.console.take_server_effects() {
    match effect {
      GameServerEffect::Follow { outcome } => flights.follow(GameFollowedLine::new(line, outcome), source),
      effect => panic!("'{line}' asked {effect:?}"),
    }
  }

  flights.begin(line, reply, source, Instant::now());

  let shown: Vec<GameConsoleShown> = flights.take_shown();

  assert_eq!(shown.len(), 1, "{shown:?}");
  assert!(!shown[0].answer.is_failed, "answered as sent: {shown:?}");
  assert_eq!(
    shown[0].answer.lines.last().map(String::as_str),
    Some("Taken once the game steps again")
  );
}

/// Settles `flights` until no line is followed, returning what they show.
fn settle_followed(flights: &mut GameConsoleFlights) -> Vec<GameConsoleShown> {
  let deadline: Instant = Instant::now() + WAIT;

  while flights.count_followed() > 0 {
    assert!(Instant::now() < deadline, "the lines' commands were never taken");
    std::thread::sleep(Duration::from_millis(1));
    flights.settle(Instant::now());
  }

  flights.take_shown()
}

#[test]
fn shows_a_line_again_with_why_the_game_refused_it_once_a_pause_steps() {
  let log: &KeptLog = KeptLog::install();
  let mut played: Played = paused();
  let mut flights: GameConsoleFlights = GameConsoleFlights::default();
  let line: &str = "inventory give no_item_7a2e";

  enter(&mut played, &mut flights, (line, GameConsoleSource::Tools));
  // However long the pause, nothing more is told and no line after it waits.
  flights.settle(Instant::now() + GameConsoleFlights::ANSWER_DEADLINE * 2);
  assert!(flights.take_shown().is_empty());
  enter(&mut played, &mut flights, ("noclip", GameConsoleSource::Drawer));

  wait_line(&mut played.ask("step 1"));

  let shown: Vec<GameConsoleShown> = settle_followed(&mut flights);

  assert_eq!(shown.len(), 1, "the refused line alone, once: {shown:?}");
  assert_eq!(
    (shown[0].text.as_str(), shown[0].source, shown[0].answer.is_failed),
    (line, GameConsoleSource::Tools, true)
  );
  assert!(shown[0].answer.lines[0].starts_with("Not taken: "), "{shown:?}");
  assert_eq!(
    log
      .find("Console line 'inventory give no_item_7a2e': Not taken: ")
      .len(),
    1
  );
}

#[test]
fn never_answers_an_agent_again_for_a_line_refused_after_its_answer() {
  let mut played: Played = paused();
  let mut flights: GameConsoleFlights = GameConsoleFlights::default();

  enter(
    &mut played,
    &mut flights,
    ("inventory give no_item", GameConsoleSource::Agent),
  );
  assert_eq!(flights.count_answered(), 1);

  wait_line(&mut played.ask("step 1"));

  assert_eq!(settle_followed(&mut flights).len(), 1);
  assert_eq!(flights.count_answered(), 1, "the answer as sent alone");
}

#[test]
fn shows_nothing_more_of_a_line_whose_game_stopped_while_paused() {
  let mut played: Played = paused();
  let mut flights: GameConsoleFlights = GameConsoleFlights::default();

  enter(
    &mut played,
    &mut flights,
    ("inventory give no_item", GameConsoleSource::Tools),
  );
  drop(played.server.game.take());

  assert!(settle_followed(&mut flights).is_empty());
}
