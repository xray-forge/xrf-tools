//! Test fixtures of the root: its assembled console, the lower crates' fixtures passed on, and a list of Rust sources.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use xrf_game_presentation::GameConsole;
use xrf_game_presentation::fixtures::fixture_played::{GamePlayedAssembly, GamePlayedFixture};
pub(crate) use xrf_game_presentation::fixtures::fixture_presentation::{temporary_directory, window_event};
pub(crate) use xrf_game_server::fixtures::fixture_server::wait_line;
pub(crate) use xrf_game_tools::fixtures::fixture_tools::screenshot_saved;
use xrf_logging::{LogFilter, LogLevels};

use crate::run::game_run::GameRun;

/// Creates the console as the run assembles it, with the tools' commands and default log levels that are installed
/// nowhere.
pub(crate) fn console() -> GameConsole {
  GameRun::create_console(Arc::new(LogLevels::new(LogFilter::without_directives())))
}

/// Assembly of the run's console, for a played fixture.
#[derive(Default)]
pub(crate) struct GameRunAssembly;

impl GamePlayedAssembly for GameRunAssembly {
  fn create_console(&self) -> GameConsole {
    console()
  }
}

/// Played fixture with the run's console.
pub(crate) type Played = GamePlayedFixture<GameRunAssembly>;

/// Lists every Rust source below `directory`, sorted.
pub(crate) fn list_rust_sources(directory: &Path) -> Vec<PathBuf> {
  let mut pending: Vec<PathBuf> = vec![directory.to_path_buf()];
  let mut sources: Vec<PathBuf> = Vec::new();

  while let Some(directory) = pending.pop() {
    for entry in xrf_fs::read_dir(&directory).expect("the sources list") {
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
