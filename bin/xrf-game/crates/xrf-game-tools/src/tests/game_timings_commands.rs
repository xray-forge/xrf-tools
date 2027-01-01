//! `timings` commands.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, MutexGuard};
use std::time::{Duration, Instant};

use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::{GameLoop, LoopSession};
use xrf_game_presentation::{GameFrameTimes, GameMainLap};
use xrf_game_settings::GameSettings;
use xrf_game_state::fixtures::fixture_states::CommandCount;
use xrf_game_state::{GamePauseReason, GameState, GameStateDigest};

use crate::tests::fixtures::{Played, WAIT, wait_line};

#[test]
fn reads_the_views_recent_frame_times_at_once_over_the_span_asked() {
  let mut played: Played = Played::running(LoopSession::default());

  assert_eq!(
    played.run("timings frame"),
    ConsoleAnswer::fail("No frame was reported over the last 5.0 s")
  );

  // Eight seconds of 20 ms frames, ending with a 50 ms hitch.
  {
    let mut frame_times: MutexGuard<'_, GameFrameTimes> = played.frame_times.lock().expect("the times");

    frame_times.push(&[20.0; 399]);
    frame_times.push(&[50.0]);
  }

  assert_eq!(
    played.run("timings frame").lines,
    vec!["248 frames over 5.0 s: median 20.0 ms, p99 20.0 ms, worst 50.0 ms (50 fps, 1% low 33)"]
  );
  assert_eq!(
    played.run("timings frame 1").lines,
    vec!["48 frames over 1.0 s: median 20.0 ms, p99 50.0 ms, worst 50.0 ms (48 fps, 1% low 20)"]
  );
  assert!(played.run("timings frame 0").is_failed);
  assert!(played.run("timings frame 11").is_failed);
  assert!(played.run("timings frame fast").is_failed);

  // The answer names what the tools draw, so a measurement cannot hide it.
  played.run("draw switch on");
  played.run("draw squads on");
  assert_eq!(
    played.run("timings frame 1").lines,
    vec![
      "48 frames over 1.0 s: median 20.0 ms, p99 50.0 ms, worst 50.0 ms (48 fps, 1% low 20)",
      "Drawing: squads, switch"
    ]
  );

  played.run("view debug albedo");
  assert_eq!(
    played.run("timings frame 1").lines[1..],
    ["Drawing: squads, switch", "Debug view: albedo"]
  );
  played.run("view debug off");
  assert_eq!(played.run("timings frame 1").lines[1..], ["Drawing: squads, switch"]);
}

#[test]
fn answers_the_loops_tick_times_by_span_as_lines_at_once() {
  let mut idle: Played = Played::new(GameSettings::default(), Vec::new());

  assert_eq!(
    idle.run("timings tick"),
    ConsoleAnswer::fail("No game runs: wait for the one opening, or start one with 'start'")
  );

  // Paused after its first tick: every span has a latest figure, but no mean or worst.
  let mut held: Played = Played::running(LoopSession {
    paused_by: vec![GamePauseReason::DEVELOPER],
    ..LoopSession::default()
  });

  let lines: Vec<String> = held.run("timings tick").lines;
  let spans: Vec<(&str, Vec<&str>)> = lines[1..43]
    .iter()
    .map(|line| (line[..15].trim_end(), line[15..].split_whitespace().collect()))
    .collect();

  assert_eq!(lines[0], "span           last ms  mean ms  worst ms");
  assert_eq!(
    spans.iter().map(|(name, _)| *name).collect::<Vec<&str>>(),
    [
      "tick",
      "step",
      "intake",
      "patrol",
      "formation",
      "crowd",
      "give way",
      "attack",
      "decide",
      "path",
      "intent",
      "interact",
      "obstacles",
      "rigid bodies",
      "knockdowns",
      "movement",
      "equip",
      "weapons",
      "projectiles",
      "ballistics",
      "effects",
      "uses",
      "health",
      "knockback",
      "stagger",
      "death",
      "vitals",
      "sound",
      "physics step",
      "game time",
      "alife",
      "read ahead",
      "animation",
      "body",
      "volumes",
      "script update",
      "logic",
      "perceive",
      "publish",
      "frame",
      "models",
      "lateness"
    ]
  );
  assert!(
    spans
      .iter()
      .all(|(_, cells)| cells.len() == 3 && cells[0].parse::<f64>().is_ok() && cells[1..] == ["-", "-"]),
    "{lines:?}"
  );
  assert_eq!(
    lines[43],
    "No second of ticks has run yet: means, worsts and late ticks come once one has"
  );

  // After a second of ticks every cell has a figure.
  let mut played: Played = Played::running(LoopSession::default());
  let deadline: Instant = Instant::now() + WAIT;
  let game: &GameLoop<GameState> = played.server.get_loop();

  while game.get_snapshots().get_timings().window.is_none() {
    assert!(Instant::now() < deadline, "no second of ticks ended");
    std::thread::sleep(Duration::from_millis(20));
  }

  let answer: ConsoleAnswer = played.run("timings tick");

  assert!(!answer.is_failed);
  assert_eq!(answer.lines.len(), 44, "{:?}", answer.lines);
  assert!(
    answer.lines[1..39].iter().all(|line| !line.contains(" -")),
    "{:?}",
    answer.lines
  );
  assert!(
    answer.lines[43].starts_with("Over the last 100 ticks, ")
      && answer.lines[43].ends_with(" began more than a tick (10.0 ms) late"),
    "{}",
    answer.lines[43]
  );
}

#[test]
fn answers_the_main_threads_times_at_once_with_no_game_and_with_one() {
  let untimed: [&str; 12] = [
    "part           last ms  mean ms  worst ms  per s",
    "iteration            -        -         -      -",
    "events               -        -         -",
    "flow                 -        -         -",
    "console              -        -         -",
    "layers update        -        -         -",
    "draw                 -        -         -",
    "build                -        -         -      -",
    "game side            -        -         -",
    "egui run             -        -         -",
    "tessellation         -        -         -",
    "No second has run yet: means, worsts and rates come once one has",
  ];
  let mut idle: Played = Played::new(GameSettings::default(), Vec::new());

  // The main thread runs while a level opens, so its times need no game.
  assert_eq!(idle.run("timings main").lines, untimed);

  let mut running: Played = Played::running(LoopSession::default());

  assert_eq!(
    running.run("timings main").lines,
    untimed,
    "a game adds nothing to them"
  );

  // One iteration gives a latest time; the mean and rate need a second.
  let mut lap: GameMainLap = GameMainLap::begin(Instant::now());

  lap.end_wait();
  running.main_times.record_iteration(&lap);

  let answer: ConsoleAnswer = running.run("timings main");
  let cells: Vec<&str> = answer.lines[1].split_whitespace().collect();

  assert!(!answer.is_failed);
  assert_eq!(cells[0], "iteration");
  assert!(cells[1].parse::<f64>().is_ok(), "{cells:?}");
  assert_eq!(cells[2..], ["-", "-", "-"]);
}

#[test]
fn reads_the_threads_times_sending_a_recorded_session_nothing() {
  let seen: Arc<AtomicUsize> = Arc::default();
  let mut played: Played = Played::running(LoopSession {
    observer: Some(Box::new(CommandCount(Arc::clone(&seen)))),
    ..LoopSession::default()
  });
  let tick: u64 = played.server.read_tick();

  for _ in 0..3 {
    assert!(!played.run("timings main").is_failed);
    assert!(!played.run("timings tick").is_failed);
  }

  let deadline: Instant = Instant::now() + WAIT;

  // Run some ticks, each seen by the observer a recording writes through.
  while played.server.read_tick() < tick + 5 {
    assert!(Instant::now() < deadline, "the loop never stepped");
    std::thread::sleep(Duration::from_millis(5));
  }

  assert_eq!(seen.load(Ordering::Relaxed), 0, "no command reached the loop");
}

#[test]
fn reads_the_tick_times_without_moving_the_state() {
  let mut played: Played = Played::running(LoopSession {
    paused_by: vec![GamePauseReason::DEVELOPER],
    ..LoopSession::default()
  });
  let digest = |played: &Played| {
    played
      .server
      .get_loop()
      .snapshot(|stepper| GameStateDigest::of(stepper.get_time().tick, stepper.get_state()))
      .recv_timeout(WAIT)
      .expect("the loop answers")
  };
  let before: GameStateDigest = digest(&played);
  let tick: u64 = played.server.read_tick();

  for _ in 0..3 {
    assert!(!played.run("timings tick").is_failed);
    assert!(!played.run("timings main").is_failed);
    assert!(!wait_line(&mut played.ask("status")).is_failed);
  }

  assert_eq!(played.server.read_tick(), tick);
  assert_eq!(digest(&played), before);
}
