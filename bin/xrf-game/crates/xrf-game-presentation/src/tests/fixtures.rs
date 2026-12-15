//! Presentation's test fixtures: its console alone, with no tools' command or state, created or played.

use std::sync::Arc;

use xrf_logging::{LogFilter, LogLevels};

use crate::console::game_console::GameConsole;
use crate::fixtures::fixture_played::{GamePlayedAssembly, GamePlayedFixture};
use crate::layer::game_extensions::GameExtensions;

/// Creates presentation's console with log commands from the default rules, installed nowhere, and no tools' command.
pub(crate) fn console() -> GameConsole {
  GameConsole::new(Arc::new(LogLevels::new(LogFilter::without_directives())))
}

/// Presentation's console played over no extension.
pub(crate) struct GamePresentationAssembly;

impl GamePlayedAssembly for GamePresentationAssembly {
  fn create_console() -> GameConsole {
    console()
  }

  fn create_extensions() -> GameExtensions {
    GameExtensions::default()
  }
}

/// Presentation's console played alone.
pub(crate) type Played = GamePlayedFixture<GamePresentationAssembly>;
