//! The root's test fixtures: the console as the run assembles it, played over the tools' extensions, and the tools',
//! presentation's and the server's fixtures, which it passes on.

use std::sync::Arc;

use xrf_game_presentation::fixtures::fixture_played::{GamePlayedAssembly, GamePlayedFixture};
pub(crate) use xrf_game_presentation::fixtures::fixture_presentation::{temporary_directory, window_event};
use xrf_game_presentation::{GameConsole, GameExtensions};
pub(crate) use xrf_game_server::fixtures::fixture_server::wait_line;
pub(crate) use xrf_game_tools::fixtures::fixture_tools::{extensions, screenshot_saved};
use xrf_logging::{LogFilter, LogLevels};

use crate::run::game_run::GameRun;

/// Creates the game console as the run assembles it, the tools' commands included, with log commands from the default
/// rules, installed nowhere.
pub(crate) fn console() -> GameConsole {
  GameRun::create_console(Arc::new(LogLevels::new(LogFilter::without_directives())))
}

/// The console played as the run assembles it, over the extensions the tools start.
pub(crate) struct GameRunAssembly;

impl GamePlayedAssembly for GameRunAssembly {
  fn create_console() -> GameConsole {
    console()
  }

  fn create_extensions() -> GameExtensions {
    extensions()
  }
}

/// The run's console played.
pub(crate) type Played = GamePlayedFixture<GameRunAssembly>;
