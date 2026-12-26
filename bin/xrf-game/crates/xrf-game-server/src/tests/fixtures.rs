//! The server's test fixtures: its commands run over a test game with no window, as presentation lends them a line, the
//! parts of a run showing each load, and the wait for a load's hold on the loop.

use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_game_console::{ConsoleAnswer, ConsoleCompletion, ConsoleRegistry, ConsoleReply};
use xrf_game_loop::LoopSession;
use xrf_game_state::{GameDefinitions, GamePauseReason, GameSpawnStart, GameState};
use xrf_job::parallel::ThreadPool;
use xrf_logging::{LogFilter, LogLevels};

use crate::console::game_server_commands::GameServerCommands;
use crate::console::game_server_effect::GameServerEffect;
use crate::console::game_server_family::GameServerFamily;
use crate::fixtures::fixture_server::{GameServerFixture, WAIT};
use crate::flow::game_server::GameServer;
use crate::host::game_configs::GameConfigs;
use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;
use crate::level::game_level::GameLevel;
use crate::load::game_load_parts::GameLoadParts;

/// Parts of a run that shows each load, reading nothing, so its loads stay held until released.
pub(crate) struct ShownParts;

impl GameLoadParts for ShownParts {
  const HAS_VIEW: bool = true;

  type Host = ();
  type Picture = ();
  type Start = ();
  type Level = ();

  fn read_host(_: &GameFileSystem, _: &GameConfigs, _: &GameDefinitions) -> XrfResult<Self::Host> {
    Ok(())
  }

  fn read_picture(_: &GameFileSystem, _: &str, _: u64) -> Option<Self::Picture> {
    None
  }

  fn read_start(_: &GameHost, _: &GameSpawnStart) -> XrfResult<Self::Start> {
    Ok(())
  }

  fn read_level(_: &Self::Host, _: &GameFileSystem, _: &GameLevel, _: &ThreadPool) -> Self::Level {}
}

/// Waits until `server`'s loop is held for a level change, or not, as `is_held` asks.
pub(crate) fn wait_load_pause<P: GameLoadParts>(server: &GameServer<P>, is_held: bool) {
  let deadline: Instant = Instant::now() + WAIT;

  while server
    .get_simulation()
    .expect("a game runs")
    .get_pace()
    .is_held_by(GamePauseReason::LOAD)
    != is_held
  {
    assert!(
      Instant::now() < deadline,
      "the loop's pace never followed the level change"
    );
    std::thread::sleep(Duration::from_millis(1));
  }
}

/// The server's commands run over a test game with no window: its registry, the game, the logger's levels and the
/// effects its lines asked of play. Its default runs no game, its levels set by no rule.
pub(crate) struct ServerConsole {
  /// The server's commands, as presentation wraps them.
  pub(crate) registry: ConsoleRegistry<GameServerFamily>,
  /// The game each line runs over.
  pub(crate) server: GameServerFixture,
  /// The process logger's levels lent to each line.
  pub(crate) log_levels: LogLevels,
  /// Effects the lines asked of play since the last take, in order.
  pub(crate) effects: Vec<GameServerEffect>,
}

impl Default for ServerConsole {
  fn default() -> Self {
    Self::over_server(GameServerFixture::default())
  }
}

impl ServerConsole {
  /// Creates the console over the test field stepped by a loop in `session`.
  pub(crate) fn running(session: LoopSession<GameState>) -> Self {
    Self::over_server(GameServerFixture::running(session))
  }

  /// Creates the console over `state`, stepped by a loop in a default session.
  pub(crate) fn over(state: GameState) -> Self {
    Self::over_server(GameServerFixture::over(state, LoopSession::default()))
  }

  /// Creates the console with no game, keeping its saves in the directory `name` (`saves_directory`).
  pub(crate) fn with_saves(name: &str) -> Self {
    Self::over_server(GameServerFixture::default().with_saves(name))
  }

  /// Creates the console over `server`.
  fn over_server(server: GameServerFixture) -> Self {
    Self {
      registry: GameServerCommands::create(),
      server,
      log_levels: LogLevels::new(LogFilter::without_directives()),
      effects: Vec::new(),
    }
  }

  /// Runs `line` against the game, returning its reply.
  pub(crate) fn ask(&mut self, line: &str) -> ConsoleReply {
    let Self {
      registry,
      server,
      log_levels,
      effects,
    } = self;

    registry.execute(&mut server.lend(log_levels, effects), line)
  }

  /// Runs `line`, which answers at once.
  pub(crate) fn run(&mut self, line: &str) -> ConsoleAnswer {
    match self.ask(line) {
      ConsoleReply::Now(answer) => answer,
      ConsoleReply::Later(_) => panic!("'{line}' answered later"),
    }
  }

  /// Completes `line` as Tab does in the drawer.
  pub(crate) fn complete(&mut self, line: &str) -> ConsoleCompletion {
    let Self {
      registry,
      server,
      log_levels,
      effects,
    } = self;

    registry.complete(&server.lend(log_levels, effects), line)
  }

  /// Takes the effects the lines asked since the last take, in order.
  pub(crate) fn take_effects(&mut self) -> Vec<GameServerEffect> {
    std::mem::take(&mut self.effects)
  }
}
