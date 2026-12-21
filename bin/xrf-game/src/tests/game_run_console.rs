//! The `console` verb's run: each line printed after `> ` with its answer, the server's commands alone, a command only
//! the window runs answered as needing one, the saves written, listed, deleted and loaded where it keeps them and
//! refused where it keeps none, and the run ended at `quit`, the input's end or the first line that fails, with no game
//! or over one adopted.

use std::path::PathBuf;
use std::sync::Arc;

use xrf_game_presentation::{GameQuitReason, GameRunEnd};
use xrf_game_server::fixtures::fixture_game_server::{create_played_server, create_server};
use xrf_game_server::fixtures::fixture_server::{saves_directory, write_save};
use xrf_game_server::{GameServer, GameServerLine, GameServerSaves};
use xrf_logging::{LogFilter, LogLevels};
use xrf_testing::GeneratedResources;

use crate::run::game_run::GameRun;
use crate::run::game_run_console::GameRunConsole;

/// How a run of lines ended and what it wrote.
struct Ran {
  end: GameRunEnd,
  output: String,
}

/// Creates a server with no game, on a tree no line it runs reads but a start's, which fails to mount it.
fn idle() -> GameServer<()> {
  create_server(GeneratedResources::path("game/console-no-tree"))
}

/// Runs the lines of `input` over `server` in a development run, returning how the run ended and what it wrote.
fn run(server: GameServer<()>, input: &str) -> Ran {
  let mut output: Vec<u8> = Vec::new();
  let end: GameRunEnd = GameRunConsole::new(server, Arc::new(LogLevels::new(LogFilter::without_directives())), true)
    .run(input.as_bytes(), &mut output)
    .expect("the lines run");

  Ran {
    end,
    output: String::from_utf8(output).expect("the answers are text"),
  }
}

/// Returns the run's end at a failed line `line`.
fn failed(line: &str) -> GameRunEnd {
  GameRunEnd::LineFailed(String::from(line))
}

#[test]
fn fails_a_game_read_with_no_game_ending_the_run_with_the_failure_exit_code() {
  let ran: Ran = run(idle(), "\n   \nstatus\nhelp\n");

  assert_eq!(ran.end, failed("status"));
  assert_eq!(ran.output, format!("> status\n{}\n", GameServerLine::NO_GAME));
  assert_eq!(GameRun::get_exit_code(&ran.end), 1);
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

  assert_eq!(ran.end, GameRunEnd::Quit(GameQuitReason::InputEnded));
  assert_eq!(GameRun::get_exit_code(&ran.end), 0);
  assert!(ran.output.starts_with("> help\n"), "{}", ran.output);
  assert!(names.contains(&"travel") && names.contains(&"status"), "{names:?}");
  assert!(
    !names.contains(&"weather") && !names.contains(&"menu") && !names.contains(&"screenshot"),
    "{names:?}"
  );
}

#[test]
fn shows_the_loggers_levels() {
  let ran: Ran = run(idle(), "log level\n");

  assert_eq!(ran.end, GameRunEnd::Quit(GameQuitReason::InputEnded));
  assert!(ran.output.starts_with("> log level\n"), "{}", ran.output);
  assert!(ran.output.lines().count() > 1, "{}", ran.output);
}

#[test]
fn fails_a_name_no_command_has() {
  let ran: Ran = run(idle(), "no_such_command\nhelp\n");

  assert_eq!(ran.end, failed("no_such_command"));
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

    assert_eq!(ran.end, failed(line));
    assert_eq!(
      ran.output,
      format!("> {line}\n'{name}' needs a window; this run has none\n")
    );
  }
}

#[test]
fn fails_a_start_whose_game_does_not_open_saying_why() {
  let ran: Ran = run(idle(), "start all\nhelp\n");
  let lines: Vec<&str> = ran.output.lines().collect();

  assert_eq!(ran.end, failed("start all"));
  assert_eq!(lines.first(), Some(&"> start all"));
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

  assert_eq!(ran.end, GameRunEnd::Quit(GameQuitReason::InputQuit), "{}", ran.output);
  assert_eq!(GameRun::get_exit_code(&ran.end), 0);
  assert_eq!(lines, ["> pause on", "> step 1", "> status", "> quit"]);
}

#[test]
fn writes_nothing_of_a_line_refused_once_a_paused_game_steps_and_runs_on() {
  let ran: Ran = run(
    create_played_server("console-refused-late"),
    "pause on\ninventory give no_item\nstep 1\nstatus\nquit\n",
  );

  assert_eq!(ran.end, GameRunEnd::Quit(GameQuitReason::InputQuit), "{}", ran.output);
  assert!(ran.output.contains("Taken once the game steps again"), "{}", ran.output);
  assert!(!ran.output.contains("Not taken"), "{}", ran.output);
}

#[test]
fn refuses_saves_in_a_run_that_keeps_none() {
  let ran: Ran = run(idle(), "saves\n");

  assert_eq!(ran.end, failed("saves"));
  assert_eq!(
    ran.output,
    format!("> saves\nNo saves were listed: {}\n", GameServerLine::NO_SAVES)
  );

  let ran: Ran = run(create_played_server("console-saves"), "save\n");

  assert_eq!(ran.end, failed("save"));
  assert!(ran.output.contains(GameServerLine::NO_SAVES), "{}", ran.output);
}

/// Returns a server with no game keeping its saves in the directory `name`, holding a save named `first light`.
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

  assert_eq!(ran.end, GameRunEnd::Quit(GameQuitReason::InputEnded), "{}", ran.output);
  assert_eq!(lines.len(), 6, "{lines:?}");
  assert_eq!(lines[0], "> saves");
  assert!(
    lines[1].starts_with("first light: zaton, 09:00, tick 40, "),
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
fn opens_the_save_a_load_read_from_its_spawn_and_fails_a_save_not_kept() {
  let ran: Ran = run(idle_with_saves("console-load"), "load second light\n");

  assert_eq!(ran.end, failed("load second light"));
  assert_eq!(
    ran.output,
    "> load second light\nNo save was loaded: there is no save named 'second light'\n"
  );

  // The save is read and its spawn opened, which the tree it plays on has none of.
  let ran: Ran = run(idle_with_saves("console-load-read"), "load\nhelp\n");
  let lines: Vec<&str> = ran.output.lines().collect();

  assert_eq!(ran.end, failed("load"));
  assert_eq!(lines[..2], ["> load", "Opening 'first light' from its spawn"]);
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

  // Opened from its spawn instead, it would fail: the tree it plays on has none.
  assert_eq!(ran.end, GameRunEnd::Quit(GameQuitReason::InputEnded), "{}", ran.output);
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

  // Of the game's own spawn and level, with no state to put in place.
  write_save(&directory, "first light", 1);

  let ran: Ran = run(
    create_played_server("console-load-failed").with_saves(GameServerSaves::new(directory)),
    "load\nstatus\n",
  );
  let lines: Vec<&str> = ran.output.lines().collect();

  assert_eq!(ran.end, failed("load"));
  assert_eq!(lines.len(), 2, "{lines:?}");
  assert!(lines[1].starts_with("No save was loaded: "), "{lines:?}");
}
