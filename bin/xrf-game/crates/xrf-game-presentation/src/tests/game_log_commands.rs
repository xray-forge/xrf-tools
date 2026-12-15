use std::sync::Arc;

use log::LevelFilter;
use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_settings::{GameSettings, GameSettingsStore};
use xrf_logging::{LogFilter, LogLevels};

use crate::console::game_console::GameConsole;
use crate::fixtures::fixture_console::lend_play;
use crate::input::game_window_input::GameWindowInput;
use crate::layer::game_extensions::GameExtensions;

/// Console over `levels`, as play holds it with no game running.
struct Console {
  console: GameConsole,
  store: GameSettingsStore,
  extensions: GameExtensions,
}

impl Console {
  fn new(levels: &Arc<LogLevels>) -> Self {
    Self {
      console: GameConsole::new(Arc::clone(levels)),
      store: GameSettingsStore::new(GameSettings::default(), Vec::new()),
      extensions: GameExtensions::default(),
    }
  }

  fn run(&mut self, line: &str) -> ConsoleAnswer {
    match self.console.execute(
      lend_play(&mut self.store, &mut self.extensions, &mut GameWindowInput::default()),
      None,
      line,
    ) {
      ConsoleReply::Now(answer) => answer,
      ConsoleReply::Later(_) => panic!("'{line}' answered later"),
    }
  }
}

#[test]
fn sets_the_level_for_one_target_prefix_and_takes_it_back_with_no_game_running() {
  let levels: Arc<LogLevels> = Arc::new(LogLevels::new(LogFilter::from_directives("info")));
  let mut console: Console = Console::new(&levels);

  assert_eq!(levels.find_level("xrf_world::weather"), LevelFilter::Info);
  assert_eq!(
    console.run("log level xrf_world trace"),
    ConsoleAnswer::succeed(vec![String::from("xrf_world logs at trace and above from now")])
  );
  assert_eq!(levels.find_level("xrf_world::weather"), LevelFilter::Trace);
  assert_eq!(levels.find_level("xrf_game_presentation::console"), LevelFilter::Info);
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

  assert_eq!(levels.find_level("xrf_world::weather"), LevelFilter::Info);
}

#[test]
fn sets_every_targets_level_with_a_level_alone() {
  let levels: Arc<LogLevels> = Arc::new(LogLevels::new(LogFilter::from_directives("info")));
  let mut console: Console = Console::new(&levels);

  assert!(!console.run("log level debug").is_failed);
  assert_eq!(levels.find_level("xrf_audio"), LevelFilter::Debug);

  console.run("log level default");

  assert_eq!(levels.find_level("xrf_audio"), LevelFilter::Info);
}

#[test]
fn refuses_a_word_that_is_no_level_and_a_target_that_is_no_module_path() {
  let levels: Arc<LogLevels> = Arc::new(LogLevels::new(LogFilter::from_directives("info")));
  let mut console: Console = Console::new(&levels);

  assert!(console.run("log level xrf_world loud").is_failed);
  assert!(console.run("log level xrf world trace").is_failed);
  assert!(console.run(&format!("log level {} trace", "a".repeat(129))).is_failed);
  assert!(console.run("log level xrf/world trace").is_failed);
  assert!(levels.list_changes().is_empty());
}
