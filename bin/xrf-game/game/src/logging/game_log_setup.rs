use std::sync::Arc;

use log::Level;
use xrf_logging::{LogFilter, LogLevels, LogSetup, LogTail, LogWatches};

use crate::directories::game_directories::GameDirectories;
use crate::logging::game_log::GameLog;

/// How the game starts logging: the process's logger, writing to the console and to this run's
/// `xrf-game.<UTC start>.<process>.log` beside the desktop app's logs, its records from information up kept for the
/// game's console, and every record it takes shown the watches the control endpoint arms.
pub struct GameLogSetup;

impl GameLogSetup {
  /// What the game's log files are named by.
  pub const LOG_NAME: &'static str = "xrf-game";

  /// How many records the console's tail holds before it is next taken: a console's worth, the oldest let go.
  const TAIL_LINES: usize = 200;

  /// Installs the process's logger, starting at `RUST_LOG` else the build's default level, and answers the tail the
  /// console takes its records from, the levels it sets and the watches waits arm.
  ///
  /// # Panics
  ///
  /// Where the process already has a logger: call it once, before anything logs.
  pub fn install(directories: &GameDirectories, version: &str) -> GameLog {
    let tail: Arc<LogTail> = Arc::new(LogTail::new(Level::Info, Self::TAIL_LINES));
    let levels: Arc<LogLevels> = Arc::new(LogLevels::new(LogFilter::from_environment()));
    let watches: Arc<LogWatches> = Arc::new(LogWatches::default());
    let setup: LogSetup = LogSetup {
      application: Self::LOG_NAME,
      version: String::from(version),
      directories: directories.get_logs_directories(),
      levels: Arc::clone(&levels),
      tail: Some(Arc::clone(&tail)),
      watches: Some(Arc::clone(&watches)),
    };

    // The logger holds its own handle to the log; the run itself only makes companion files, which the game has none of.
    let _ = setup.install();

    GameLog { tail, levels, watches }
  }
}
