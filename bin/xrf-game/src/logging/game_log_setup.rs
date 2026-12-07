use std::path::PathBuf;
use std::sync::Arc;

use log::Level;
use xrf_logging::{LogFilter, LogLevels, LogSetup, LogTail, LogWatches};

use crate::directories::game_directories::GameDirectories;
use crate::logging::game_log::GameLog;

/// Game logging setup: the process logger writes to the console and to `xrf-game.<UTC start>.<process>.log` beside the
/// desktop app's logs, keeps info and above for the console, and shows every record to control endpoint watches.
pub struct GameLogSetup;

impl GameLogSetup {
  /// Log file name prefix.
  pub const LOG_NAME: &'static str = "xrf-game";

  /// Console tail capacity between takes; the oldest records drop.
  const TAIL_LINES: usize = 200;

  /// Installs the process logger at `RUST_LOG` or the build default, returning the console tail, levels and watches.
  ///
  /// # Panics
  ///
  /// Panics when the process already has a logger; call it once, before anything logs.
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

    // The logger holds its own handle to the log; the run itself only makes companion files, and the game has none.
    let file: Option<PathBuf> = setup.install().map(|run| run.log.path);

    GameLog {
      tail,
      levels,
      watches,
      file,
    }
  }
}
