//! Presentation's test fixtures: its console alone, with no tools' command or state, created or played, and a server
//! whose loads a view is told of.

use std::sync::Arc;

use xrf_game_server::fixtures::fixture_game_server::create_server;
use xrf_game_server::{GameLoadId, GameServer, GameServerNotice};
use xrf_game_state::{GameLoadSource, GameRules};
use xrf_logging::{LogFilter, LogLevels};

use crate::console::game_console::GameConsole;
use crate::fixtures::fixture_played::{GamePlayedAssembly, GamePlayedFixture};
use crate::fixtures::fixture_presentation::temporary_directory;
use crate::load::game_presentation_load::GamePresentationLoad;

/// Creates presentation's console with log commands from the default rules, installed nowhere, and no tools' command.
pub(crate) fn console() -> GameConsole {
  GameConsole::new(
    Arc::new(LogLevels::new(LogFilter::without_directives())),
    Box::new(GameConsole::create_registry()),
  )
}

/// Presentation's console played with no tools.
#[derive(Default)]
pub(crate) struct GamePresentationAssembly;

impl GamePlayedAssembly for GamePresentationAssembly {
  fn create_console(&self) -> GameConsole {
    console()
  }
}

/// Presentation's console played alone.
pub(crate) type Played = GamePlayedFixture<GamePresentationAssembly>;

/// Creates a server with no game, on a tree that is not there.
pub(crate) fn create_idle_server() -> GameServer<GamePresentationLoad> {
  create_server(temporary_directory("no-tree"))
}

/// Begins a load on `server`, returning its id, unlike every other's of it.
pub(crate) fn begin_load(server: &mut GameServer<GamePresentationLoad>) -> GameLoadId {
  server.start_spawn("all", GameLoadSource::new_game(Some(7), GameRules::default()));

  server
    .take_notices()
    .iter()
    .find_map(|notice| match notice {
      GameServerNotice::Loading { load, .. } => Some(*load),
      _ => None,
    })
    .expect("a start is told as a load")
}
