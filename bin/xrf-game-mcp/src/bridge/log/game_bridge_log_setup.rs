use std::sync::Arc;

use xrf_logging::{LogFilter, LogLevels, LogSetup};

use crate::bridge::log::game_logs::GameLogs;

/// Logging of the bridge itself, whose standard output carries only the MCP protocol.
///
/// It writes to standard error, which an MCP client keeps in its server log, and to
/// `xrf-game-mcp.<UTC start>.<process>.log` beside the game's logs, keeping the last `LogRun::KEPT_RUNS`. The name
/// lacks `GameLogs::PREFIX`, so reads of the game's logs skip it.
pub struct GameBridgeLogSetup;

impl GameBridgeLogSetup {
  /// Log file name prefix, the bridge's executable name.
  pub const LOG_NAME: &'static str = "xrf-game-mcp";

  /// Levels without `RUST_LOG`: warnings, plus info from the bridge and from the logger, which names its file.
  pub const DEFAULT_LEVELS: &'static str = "warn,xrf_logging=info,xrf_game_mcp=info";

  /// Installs the process logger at `RUST_LOG` or [`Self::DEFAULT_LEVELS`], before anything logs.
  ///
  /// # Panics
  ///
  /// Panics when the process already has a logger; call it once, first in `main`.
  pub fn install() {
    let setup: LogSetup = LogSetup {
      application: Self::LOG_NAME,
      version: String::from(env!("CARGO_PKG_VERSION")),
      directories: GameLogs::locate_directories(),
      levels: Arc::new(LogLevels::new(
        LogFilter::from_environment().with_defaults(Self::DEFAULT_LEVELS),
      )),
      tail: None,
      watches: None,
    };

    // The logger holds its own handle, and the returned run only creates companion files, which the bridge has none of.
    setup.install();
  }
}
