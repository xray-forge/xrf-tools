//! Pause and step commands, and commands sent while paused.

use std::time::{Duration, Instant};

use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_loop::{LoopPauseReason, LoopSession};
use xrf_game_movement::MovementMode;
use xrf_game_state::{GameCommandKind, GamePauseReason, GameTimeCommand, GameWorldCommand};

use crate::console::game_server_effect::GameServerEffect;
use crate::fixtures::fixture_server::{WAIT, wait_line};
use crate::tests::fixtures::ServerConsole;

#[test]
fn answers_a_command_sent_while_paused_at_once_and_one_to_a_stopped_loop_not_taken() {
  let mut played: ServerConsole = ServerConsole::running(LoopSession::default());

  wait_line(&mut played.ask("pause on"));
  played.server.wait_still();

  // No tick answers it while paused, so it is answered when sent.
  assert!(matches!(
    played.server.send(
      GameCommandKind::World(GameWorldCommand::Time(GameTimeCommand::SetFactor { factor: -1.0 })),
      "time factor = -1"
    ),
    ConsoleReply::Now(ConsoleAnswer { ref lines, is_failed: false, .. })
      if lines[..] == ["time factor = -1", "Taken once the game steps again"]
  ));

  wait_line(&mut played.ask("pause off"));

  // The loop stops before a tick takes the command, so the reply must end with a failure.
  let mut reply: ConsoleReply = played
    .server
    .send(GameCommandKind::World(GameWorldCommand::Noclip), "Movement switched");

  drop(played.server.game.take());

  let answer: ConsoleAnswer = wait_line(&mut reply);

  assert!(
    answer == ConsoleAnswer::succeed(vec![String::from("Movement switched")])
      || answer == ConsoleAnswer::fail("Not taken: the game loop stopped"),
    "{answer:?}"
  );
}

#[test]
fn pause_switches_the_developer_hold() {
  let mut stopped: ServerConsole = ServerConsole::default();

  assert_eq!(
    stopped.run("pause"),
    ConsoleAnswer::fail("No game runs: wait for the one opening, or start one with 'start'")
  );

  let mut played: ServerConsole = ServerConsole::running(LoopSession::default());
  let paused: ConsoleAnswer = wait_line(&mut played.ask("pause"));
  let tick: u64 = played.server.read_tick();

  assert_eq!(paused.lines, [format!("Paused at tick {tick}")]);
  assert!(played.server.read_pace().is_held_by(GamePauseReason::DEVELOPER));
  assert_eq!(wait_line(&mut played.ask("pause")).lines, ["Running"]);
  assert!(played.server.read_pace().is_running());

  for _ in 0..2 {
    assert!(wait_line(&mut played.ask("pause ON")).lines[0].starts_with("Paused at tick "));
  }

  assert_eq!(wait_line(&mut played.ask("pause off")).lines, ["Running"]);
  assert!(played.run("pause maybe").is_failed);
  assert!(played.server.read_pace().is_running(), "a refusal changes nothing");
}

#[test]
fn step_answers_the_tick_it_pauses_at() {
  let mut played: ServerConsole = ServerConsole::running(LoopSession::default());

  wait_line(&mut played.ask("pause on"));

  let from: u64 = played.server.wait_still();

  assert_eq!(
    wait_line(&mut played.ask("step 10")).lines,
    [format!("Steps 10 ticks from tick {from}, pausing at {}", from + 10)]
  );
  assert_eq!(played.server.wait_still(), from + 10);
  assert_eq!(
    wait_line(&mut played.ask("step")).lines,
    [format!(
      "Steps 1 tick from tick {}, pausing at {}",
      from + 10,
      from + 11
    )]
  );
  assert_eq!(played.server.wait_still(), from + 11);

  // Refused before the loop receives anything.
  for (line, refusal) in [
    ("step 0", "ticks is 0, past its bounds 1 to 360000"),
    ("step 360001", "ticks is 360001, past its bounds 1 to 360000"),
    (
      "step 999999999999",
      "ticks is 999999999999, past its bounds 1 to 360000",
    ),
    (
      "step 99999999999999999999999999",
      "ticks is 99999999999999999999999999, past its bounds 1 to 360000",
    ),
    ("step -3", "ticks is -3, past its bounds 1 to 360000"),
    ("step fast", "ticks is a whole number, not 'fast'"),
  ] {
    assert_eq!(played.run(line), ConsoleAnswer::fail(refusal), "{line}");
  }

  assert_eq!(played.server.wait_still(), from + 11);
}

#[test]
fn refuses_the_pace_and_time_lines_it_does_not_take_in_the_models_words_before_anything_runs() {
  let mut played: ServerConsole = ServerConsole::running(LoopSession::default());

  for (line, refusal) in [
    ("pause maybe", "'maybe' is neither on nor off"),
    ("pause On Now", "'Now' is past what pause takes"),
    ("step 1 2", "'2' is past what step takes"),
    ("time factor 0", "factor is 0, past its bound above 0"),
    ("time factor -1", "factor is -1, past its bound above 0"),
    ("time factor inf", "factor is a finite number, not 'inf'"),
    ("time factor 1e39", "factor is a number an f32 holds, not '1e39'"),
    ("time factor 6 fast", "'fast' is past what time factor takes"),
    // A word that is no verb reads as the time of day; a mistyped verb names the nearest one.
    ("time 25:00", "'25:00' is no time of day: give hh:mm, as 22:00"),
    ("time noon", "'noon' is no time of day: give hh:mm, as 22:00"),
    (
      "time faktor 3",
      "'3' is past what time takes; did you mean 'time factor'?",
    ),
    ("time 22 00", "'00' is past what time takes"),
  ] {
    assert_eq!(played.run(line), ConsoleAnswer::fail(refusal), "{line}");
  }

  assert!(played.server.read_pace().is_running(), "a refusal changes nothing");
  assert_eq!(
    wait_line(&mut played.ask("time factor")).lines,
    vec!["time factor = 10"]
  );
}

#[test]
fn pause_during_a_step_stops_it_where_it_stands_and_pause_off_ends_it_running() {
  let mut played: ServerConsole = ServerConsole::running(LoopSession::default());

  for line in ["pause", "pause on"] {
    let until: u64 = played.server.read_tick() + 100_000;

    wait_line(&mut played.ask("step 100000"));

    let paused: ConsoleAnswer = wait_line(&mut played.ask(line));
    let tick: u64 = played.server.wait_still();

    assert!(
      paused.lines[0].starts_with("Step to tick "),
      "{line}: {:?}",
      paused.lines
    );
    assert_eq!(
      paused.lines[0].split(": ").nth(1),
      Some(format!("paused at tick {tick}").as_str())
    );
    assert!(tick < until);
    std::thread::sleep(Duration::from_millis(30));
    assert_eq!(played.server.read_tick(), tick, "{line} held the game where it stood");
  }

  wait_line(&mut played.ask("step 100000"));

  let resumed: ConsoleAnswer = wait_line(&mut played.ask("pause off"));

  assert!(resumed.lines[0].ends_with(" ended: running"), "{:?}", resumed.lines);
  assert!(played.server.read_pace().is_running());
}

#[test]
fn pause_off_names_who_still_holds() {
  let mut played: ServerConsole = ServerConsole::running(LoopSession::default());

  played
    .server
    .get_loop()
    .pause(LoopPauseReason::new("menu"))
    .recv_timeout(WAIT)
    .expect("the loop takes the hold");
  wait_line(&mut played.ask("pause on"));

  assert_eq!(wait_line(&mut played.ask("pause off")).lines, ["Still paused by: menu"]);
  assert!(played.server.read_pace().is_paused());
}

#[test]
fn a_command_sent_while_paused_is_not_taken_by_a_save_loaded_next() {
  let mut played: ServerConsole = ServerConsole::running(LoopSession::default());

  wait_line(&mut played.ask("pause on"));

  let tick: u64 = played.server.wait_still();

  played.run("noclip");

  let mut effects: Vec<GameServerEffect> = played.take_effects();
  let Some(GameServerEffect::Follow { outcome }) = effects.last_mut() else {
    panic!("the line's outcome is followed");
  };

  played
    .server
    .get_loop()
    .restore(tick, |_| Ok(()))
    .recv_timeout(WAIT)
    .expect("the loop answers")
    .expect("restored");

  assert_eq!(
    outcome.try_take(Instant::now()),
    Some(Ok(ConsoleAnswer::fail(
      "Not taken: a save was loaded before the game took it"
    )))
  );

  wait_line(&mut played.ask("step 1"));
  played.server.wait_still();

  assert_eq!(
    played
      .server
      .get_loop()
      .snapshot(|stepper| stepper.get_state().get_player_mover().expect("a mover").get_mode())
      .recv_timeout(WAIT)
      .expect("the loop answers"),
    MovementMode::Fly,
    "as loaded"
  );
}

#[test]
fn a_command_sent_as_a_load_lets_go_answers_with_its_tick() {
  let mut played: ServerConsole = ServerConsole::running(LoopSession {
    paused_by: vec![GamePauseReason::LOAD],
    ..LoopSession::default()
  });
  let mut answer: ConsoleReply = played.ask("noclip");

  assert!(matches!(answer, ConsoleReply::Later(_)), "not told as paused");

  drop(played.server.get_loop().resume(GamePauseReason::LOAD));

  assert_eq!(wait_line(&mut answer).lines, ["Movement switched"]);
}

#[test]
fn a_command_sent_while_paused_says_when_it_is_taken() {
  let mut played: ServerConsole = ServerConsole::running(LoopSession::default());

  wait_line(&mut played.ask("pause on"));

  let tick: u64 = played.server.wait_still();

  assert_eq!(
    played.run("noclip").lines,
    ["Movement switched", "Taken once the game steps again"]
  );

  let mode = |played: &ServerConsole| {
    played
      .server
      .get_loop()
      .snapshot(|stepper| stepper.get_state().get_player_mover().expect("a mover").get_mode())
      .recv_timeout(WAIT)
      .expect("the loop answers")
  };

  assert_eq!(mode(&played), MovementMode::Fly, "waiting for the tick that takes it");

  wait_line(&mut played.ask("step 1"));

  assert_eq!(played.server.wait_still(), tick + 1);
  assert_eq!(mode(&played), MovementMode::Walk, "taken by the step's tick");

  wait_line(&mut played.ask("pause off"));

  assert_eq!(wait_line(&mut played.ask("noclip")).lines, ["Movement switched"]);
}
