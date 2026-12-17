//! The root's test fixtures: the console as the run assembles it, played, and the tools', presentation's and the
//! server's fixtures, which it passes on; and the Rust sources the tests of the code itself read.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use xrf_game_presentation::GameConsole;
use xrf_game_presentation::fixtures::fixture_played::{GamePlayedAssembly, GamePlayedFixture};
pub(crate) use xrf_game_presentation::fixtures::fixture_presentation::{temporary_directory, window_event};
pub(crate) use xrf_game_server::fixtures::fixture_server::wait_line;
pub(crate) use xrf_game_tools::fixtures::fixture_tools::screenshot_saved;
use xrf_logging::{LogFilter, LogLevels};

use crate::run::game_run::GameRun;

/// Creates the game console as the run assembles it, the tools' commands included, with log commands from the default
/// rules, installed nowhere.
pub(crate) fn console() -> GameConsole {
  GameRun::create_console(Arc::new(LogLevels::new(LogFilter::without_directives())))
}

/// The console played as the run assembles it.
#[derive(Default)]
pub(crate) struct GameRunAssembly;

impl GamePlayedAssembly for GameRunAssembly {
  fn create_console(&self) -> GameConsole {
    console()
  }
}

/// The run's console played.
pub(crate) type Played = GamePlayedFixture<GameRunAssembly>;

/// Lists every Rust source below `directory`, sorted.
pub(crate) fn list_rust_sources(directory: &Path) -> Vec<PathBuf> {
  let mut pending: Vec<PathBuf> = vec![directory.to_path_buf()];
  let mut sources: Vec<PathBuf> = Vec::new();

  while let Some(directory) = pending.pop() {
    for entry in fs::read_dir(&directory).expect("the sources list") {
      let path: PathBuf = entry.expect("a source entry").path();

      if path.is_dir() {
        pending.push(path);
      } else if path.extension().is_some_and(|extension| extension == "rs") {
        sources.push(path);
      }
    }
  }

  sources.sort();
  sources
}
