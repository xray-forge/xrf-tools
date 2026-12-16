use log::LevelFilter;
use xrf_game_console::ConsoleAnswer;
use xrf_logging::{LogFilter, LogLevels};

use crate::tests::fixtures::ServerConsole;

/// The server's console with no game running, its log levels started from `info`.
fn console() -> ServerConsole {
  ServerConsole {
    log_levels: LogLevels::new(LogFilter::from_directives("info")),
    ..ServerConsole::default()
  }
}

#[test]
fn sets_the_level_for_one_target_prefix_and_takes_it_back_with_no_game_running() {
  let mut console: ServerConsole = console();

  assert_eq!(console.log_levels.find_level("xrf_world::weather"), LevelFilter::Info);
  assert_eq!(
    console.run("log level xrf_world trace"),
    ConsoleAnswer::succeed(vec![String::from("xrf_world logs at trace and above from now")])
  );
  assert_eq!(console.log_levels.find_level("xrf_world::weather"), LevelFilter::Trace);
  assert_eq!(
    console.log_levels.find_level("xrf_game_presentation::console"),
    LevelFilter::Info
  );
  assert_eq!(
    console.run("log level xrf_world"),
    ConsoleAnswer::succeed(vec![String::from("xrf_world logs at trace and above")])
  );
  assert_eq!(
    console.run("log level").lines,
    vec![
      String::from("Started from RUST_LOG 'info'"),
      String::from("Set while running: xrf_world at trace"),
    ]
  );

  console.run("log level xrf_world default");

  assert_eq!(console.log_levels.find_level("xrf_world::weather"), LevelFilter::Info);
}

#[test]
fn sets_every_targets_level_with_a_level_alone() {
  let mut console: ServerConsole = console();

  assert!(!console.run("log level debug").is_failed);
  assert_eq!(console.log_levels.find_level("xrf_audio"), LevelFilter::Debug);

  console.run("log level default");

  assert_eq!(console.log_levels.find_level("xrf_audio"), LevelFilter::Info);
}

#[test]
fn refuses_a_word_that_is_no_level_and_a_target_that_is_no_module_path() {
  let mut console: ServerConsole = console();

  assert!(console.run("log level xrf_world loud").is_failed);
  assert!(console.run("log level xrf world trace").is_failed);
  assert!(console.run(&format!("log level {} trace", "a".repeat(129))).is_failed);
  assert!(console.run("log level xrf/world trace").is_failed);
  assert!(console.log_levels.list_changes().is_empty());
}
