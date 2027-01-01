//! Run of the `console` verb: answers, window-only commands, saves and the run's end.

use std::io::{self, ErrorKind, Write};
use std::path::PathBuf;
use std::sync::Arc;

use xrf_game_server::fixtures::fixture_game_server::{create_played_server, create_server};
use xrf_game_server::fixtures::fixture_server::{saves_directory, write_save};
use xrf_game_server::{GameServer, GameServerLine, GameServerSaves};
use xrf_logging::{LogFilter, LogLevels};
use xrf_testing::GeneratedResources;

use crate::run::game_exit::GameExit;
use crate::run::headless::game_run_console::GameRunConsole;

struct Ran {
  exit: GameExit,
  output: String,
}

/// The tree does not exist, so a `start` fails to mount it.
fn idle() -> GameServer<()> {
  create_server(GeneratedResources::path("game/console-no-tree"))
}

fn run(server: GameServer<()>, input: &str) -> Ran {
  let mut output: Vec<u8> = Vec::new();
  let exit: GameExit = GameRunConsole::new(server, Arc::new(LogLevels::new(LogFilter::without_directives())), true)
    .run(input.as_bytes(), &mut output)
    .expect("the lines run");

  Ran {
    exit,
    output: String::from_utf8(output).expect("the answers are text"),
  }
}

/// Output whose reader has left.
struct ClosedOutput;

impl Write for ClosedOutput {
  fn write(&mut self, _: &[u8]) -> io::Result<usize> {
    Err(io::Error::from(ErrorKind::BrokenPipe))
  }

  fn flush(&mut self) -> io::Result<()> {
    Ok(())
  }
}

fn run_unread(input: &str) -> GameExit {
  GameRunConsole::new(idle(), Arc::new(LogLevels::new(LogFilter::without_directives())), true)
    .run(input.as_bytes(), &mut ClosedOutput)
    .expect("a closed output is no error")
}

fn failed(line: &str) -> GameExit {
  GameExit::new(1, format!("the console line '{line}' failed"))
}

fn input_ended() -> GameExit {
  GameExit::new(0, "the console's input ended")
}

fn quit() -> GameExit {
  GameExit::new(0, "`quit` from the console's input")
}

#[test]
fn fails_a_game_read_with_no_game_ending_the_run_with_the_failure_exit_code() {
  let ran: Ran = run(idle(), "\n   \nstatus\nhelp\n");

  assert_eq!(ran.exit, failed("status"));
  assert_eq!(ran.output, format!("> status\n{}\n", GameServerLine::NO_GAME));
}

#[test]
fn lists_the_servers_commands_alone_and_ends_at_the_inputs_end() {
  let ran: Ran = run(idle(), "help\n");
  let names: Vec<&str> = ran
    .output
    .lines()
    .skip(1)
    .filter_map(|line| line.split_whitespace().next())
    .collect();

  assert_eq!(ran.exit, input_ended());
  assert!(ran.output.starts_with("> help\n"), "{}", ran.output);
  assert!(names.contains(&"travel") && names.contains(&"status"), "{names:?}");
  assert!(
    !names.contains(&"weather") && !names.contains(&"menu") && !names.contains(&"screenshot"),
    "{names:?}"
  );
}

#[test]
fn ends_after_the_line_whose_answer_no_one_reads_keeping_its_verdict() {
  assert_eq!(
    run_unread("help\nno_such_command\n"),
    GameExit::new(0, "the reader of the console's answers is gone")
  );
  assert_eq!(run_unread("no_such_command\nhelp\n"), failed("no_such_command"));
  assert_eq!(run_unread("quit\n"), quit());
}

#[test]
fn shows_the_loggers_levels() {
  let ran: Ran = run(idle(), "log level\n");

  assert_eq!(ran.exit, input_ended());
  assert!(ran.output.starts_with("> log level\n"), "{}", ran.output);
  assert!(ran.output.lines().count() > 1, "{}", ran.output);
}

#[test]
fn fails_a_name_no_command_has() {
  let ran: Ran = run(idle(), "no_such_command\nhelp\n");

  assert_eq!(ran.exit, failed("no_such_command"));
  assert_eq!(
    ran.output,
    "> no_such_command\nUnknown command or variable 'no_such_command'; `help` lists them\n"
  );
}

#[test]
fn fails_a_command_or_group_only_the_window_runs_saying_it_needs_one() {
  for (line, name) in [
    ("weather set clear", "weather set"),
    ("weather", "weather"),
    ("screenshot", "screenshot"),
    ("menu", "menu"),
    ("camera free on", "camera free"),
    ("camera", "camera"),
  ] {
    let ran: Ran = run(idle(), &format!("{line}\n"));

    assert_eq!(ran.exit, failed(line));
    assert_eq!(
      ran.output,
      format!("> {line}\n'{name}' needs a window; this run has none\n")
    );
  }
}

#[test]
fn fails_a_start_whose_game_does_not_open_saying_why() {
  let ran: Ran = run(idle(), "start\nhelp\n");
  let lines: Vec<&str> = ran.output.lines().collect();

  assert_eq!(ran.exit, failed("start"));
  assert_eq!(lines.first(), Some(&"> start"));
  assert!(
    lines
      .last()
      .is_some_and(|line| line.starts_with("The game did not start: ")),
    "{lines:?}"
  );
}

#[test]
fn pauses_steps_and_reads_a_game_then_quits_before_the_lines_after() {
  let ran: Ran = run(
    create_played_server("console-played"),
    "pause on\nstep 1\nstatus\nquit\nstatus\n",
  );
  let lines: Vec<&str> = ran.output.lines().filter(|line| line.starts_with("> ")).collect();

  assert_eq!(ran.exit, quit(), "{}", ran.output);
  assert_eq!(lines, ["> pause on", "> step 1", "> status", "> quit"]);
}

#[test]
fn writes_nothing_of_a_line_refused_once_a_paused_game_steps_and_runs_on() {
  let ran: Ran = run(
    create_played_server("console-refused-late"),
    "pause on\ninventory drop 7254\nstep 1\nstatus\nquit\n",
  );

  assert_eq!(ran.exit, quit(), "{}", ran.output);
  assert!(ran.output.contains("Taken once the game steps again"), "{}", ran.output);
  assert!(!ran.output.contains("Not taken"), "{}", ran.output);
}

#[test]
fn refuses_saves_in_a_run_that_keeps_none() {
  let ran: Ran = run(idle(), "saves\n");

  assert_eq!(ran.exit, failed("saves"));
  assert_eq!(
    ran.output,
    format!("> saves\nNo saves were listed: {}\n", GameServerLine::NO_SAVES)
  );

  let ran: Ran = run(create_played_server("console-saves"), "save\n");

  assert_eq!(ran.exit, failed("save"));
  assert!(ran.output.contains(GameServerLine::NO_SAVES), "{}", ran.output);
}

fn idle_with_saves(name: &str) -> GameServer<()> {
  let directory: PathBuf = saves_directory(name);

  write_save(&directory, "first light", 1);

  idle().with_saves(GameServerSaves::new(directory))
}

#[test]
fn lists_and_deletes_the_saves_kept_where_the_run_names() {
  let ran: Ran = run(
    idle_with_saves("console-list"),
    "saves\nsaves delete first light\nsaves\n",
  );
  let lines: Vec<&str> = ran.output.lines().collect();

  assert_eq!(ran.exit, input_ended(), "{}", ran.output);
  assert_eq!(lines.len(), 6, "{lines:?}");
  assert_eq!(lines[0], "> saves");
  assert!(
    lines[1].starts_with("first light: shore, 09:00, tick 40, "),
    "{lines:?}"
  );
  assert_eq!(
    lines[2..],
    [
      "> saves delete first light",
      "Deleted 'first light'",
      "> saves",
      "No saves"
    ]
  );
}

#[test]
fn opens_the_save_a_load_read_as_a_new_session_and_fails_a_save_not_kept() {
  let ran: Ran = run(idle_with_saves("console-load"), "load second light\n");

  assert_eq!(ran.exit, failed("load second light"));
  assert_eq!(
    ran.output,
    "> load second light\nNo save was loaded: there is no save named 'second light'\n"
  );

  // The save reads, but the tree has no level.
  let ran: Ran = run(idle_with_saves("console-load-read"), "load\nhelp\n");
  let lines: Vec<&str> = ran.output.lines().collect();

  assert_eq!(ran.exit, failed("load"));
  assert_eq!(lines[..2], ["> load", "Opening 'first light' as a new session"]);
  assert!(
    lines
      .last()
      .is_some_and(|line| line.starts_with("The game did not start: ")),
    "{lines:?}"
  );
}

#[test]
fn saves_the_game_played_and_loads_the_save_in_place_of_it() {
  let ran: Ran = run(
    create_played_server("console-save").with_saves(GameServerSaves::new(saves_directory("console-save"))),
    "save\nload\nstatus\n",
  );
  let lines: Vec<&str> = ran.output.lines().collect();

  // Opened as a new session instead, the save would fail, since the tree has no level.
  assert_eq!(ran.exit, input_ended(), "{}", ran.output);
  assert_eq!(lines[..2], ["> save", "Saved 'Quick save 1'"], "{lines:?}");
  assert!(lines[2].contains("taken at tick "), "{lines:?}");
  assert_eq!(lines[4], "> load", "{lines:?}");
  assert!(
    lines[5].starts_with("Loaded 'Quick save 1' at tick ") && lines[5].ends_with(", its digest proven"),
    "{lines:?}"
  );
  assert_eq!(lines[6], "> status", "{lines:?}");
}

#[test]
fn fails_a_load_whose_save_is_not_put_in_place_saying_why_once() {
  let directory: PathBuf = saves_directory("console-load-failed");

  // The save has the game's own level, but no state to load.
  write_save(&directory, "first light", 1);

  let ran: Ran = run(
    create_played_server("console-load-failed").with_saves(GameServerSaves::new(directory)),
    "load\nstatus\n",
  );
  let lines: Vec<&str> = ran.output.lines().collect();

  assert_eq!(ran.exit, failed("load"));
  assert_eq!(lines.len(), 2, "{lines:?}");
  assert!(lines[1].starts_with("No save was loaded: "), "{lines:?}");
}
