//! `screenshot` answered as the tools' writer saves it, sending the loop nothing.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_loop::{LoopCommandLog, LoopSession};
use xrf_game_presentation::{GameScreenshotKind, GameScreenshotPlace};
use xrf_game_settings::GameSettings;
use xrf_game_state::GameCommand;
use xrf_game_state::fixtures::fixture_states::CommandCount;

use crate::tests::fixtures::{GameScreenshotAskedFixture, Played, screenshot_saved, wait_line};

#[test]
fn screenshot_takes_clean_or_tools_and_refuses_anything_else() {
  let mut played: Played = Played::running(LoopSession::default());
  let asked = |kind: GameScreenshotKind| {
    vec![GameScreenshotAskedFixture {
      kind,
      place: GameScreenshotPlace::Screenshots,
    }]
  };

  for (line, kind) in [
    ("screenshot", GameScreenshotKind::Clean),
    ("screenshot clean", GameScreenshotKind::Clean),
    ("screenshot  tools ", GameScreenshotKind::Tools),
    ("screenshot TOOLS", GameScreenshotKind::Tools),
  ] {
    let mut reply: ConsoleReply = played.ask(line);

    assert!(
      reply.try_answer(Instant::now()).is_none(),
      "'{line}' answers once saved"
    );
    assert_eq!(
      played.answer_asks(|kind| Ok(screenshot_saved(kind))),
      asked(kind),
      "{line}"
    );
    assert_eq!(
      wait_line(&mut reply).lines,
      [
        String::from("Screenshot saved: ss_2026-11-30_14-03-22_(zaton).png"),
        format!(
          "In {}: 3840 x 2160 px, 14123456 bytes",
          std::path::Path::new("screenshots").display()
        )
      ]
    );
  }

  let mut failed: ConsoleReply = played.ask("screenshot");

  played.answer_asks(|_| Err(String::from("the window drew no frame to take in 10 s")));

  assert_eq!(
    wait_line(&mut failed),
    ConsoleAnswer::fail("No screenshot was saved: the window drew no frame to take in 10 s")
  );

  for (line, refusal) in [
    ("screenshot jpg", "'jpg' is no kind: one of clean, tools"),
    ("screenshot clean tools", "'tools' is past what screenshot takes"),
  ] {
    assert_eq!(played.run(line), ConsoleAnswer::fail(refusal));
  }

  assert!(
    played.answer_asks(|kind| Ok(screenshot_saved(kind))).is_empty(),
    "a refused line asks play nothing"
  );
}

#[test]
fn screenshot_while_the_level_opens_says_no_game_runs() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());

  assert_eq!(
    played.run("screenshot"),
    ConsoleAnswer::fail("No game runs: wait for the one opening, or start one with 'start <spawn>'")
  );
  assert!(played.answer_asks(|kind| Ok(screenshot_saved(kind))).is_empty());
}

#[test]
fn a_screenshot_sends_the_loop_nothing_running_paused_or_replaying() {
  let taken: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
  let mut played: Played = Played::running(LoopSession {
    observer: Some(Box::new(CommandCount(Arc::clone(&taken)))),
    ..LoopSession::default()
  });

  played.server.wait_frame();

  let shoot = |played: &mut Played| {
    let mut reply: ConsoleReply = played.ask("screenshot tools");

    played.answer_asks(|kind| Ok(screenshot_saved(kind)));

    assert!(!wait_line(&mut reply).is_failed);
  };

  shoot(&mut played);
  wait_line(&mut played.ask("pause on"));

  let tick: u64 = played.server.wait_still();

  shoot(&mut played);
  wait_line(&mut played.ask("step 10"));
  assert_eq!(played.server.wait_still(), tick + 10);
  assert_eq!(taken.load(Ordering::SeqCst), 0, "no tick took a command from a shot");

  let mut log: LoopCommandLog<GameCommand> = LoopCommandLog::default();

  log.end_at(100_000);

  let mut replaying: Played = Played::running(LoopSession {
    replay: Some(log.into()),
    ..LoopSession::default()
  });

  replaying.server.wait_frame();
  assert!(replaying.run("noclip").is_failed, "a live command is let go");
  shoot(&mut replaying);
}
