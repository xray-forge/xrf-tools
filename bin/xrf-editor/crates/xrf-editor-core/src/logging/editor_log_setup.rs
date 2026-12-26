use std::io;
use std::sync::Arc;

use xrf_logging::{LogFile, LogFilter, LogLevels, LogRun, LogSetup};

use crate::directories::EditorDirectories;
use crate::logging::ui::UiLog;

/// Application logging setup: the process logger and the run's UI log.
pub struct EditorLogSetup;

impl EditorLogSetup {
  /// Log file name prefix: `xrf-editor.<UTC start>.<process>.log`.
  pub const LOG_NAME: &'static str = "xrf-editor";

  /// UI log suffix: `xrf-editor.<UTC start>.<process>.ui.log`.
  const UI_LOG_SUFFIX: &'static str = ".ui.log";

  /// Installs the process logger and returns this run's UI log.
  ///
  /// Records that pass `RUST_LOG` or the build default go to the console and the run's log file. The file is in
  /// `appdata/logs` beside the executable, else in the local data directory of the bundle `identifier`. The UI log is
  /// closed when its file or the run log failed to open.
  ///
  /// # Panics
  ///
  /// Panics when the process already has a logger; call it once, before anything logs.
  pub fn install(identifier: &str, version: &str) -> UiLog {
    // The application never changes levels while it runs, so only the logger keeps them.
    let levels: Arc<LogLevels> = Arc::new(LogLevels::new(LogFilter::from_environment()));
    let setup: LogSetup = LogSetup {
      application: Self::LOG_NAME,
      version: String::from(version),
      directories: EditorDirectories::for_identifier(identifier).get_logs_directories(),
      levels: Arc::clone(&levels),
      tail: None,
      watches: None,
    };

    match setup.install() {
      Some(run) => Self::open_ui_log(&run, version, levels.get_rules()),
      None => UiLog::closed(),
    }
  }

  /// Opens the UI log of `run`, filtered by `filter`, or a closed one when its file fails to open. Both are logged.
  fn open_ui_log(run: &LogRun, version: &str, filter: &LogFilter) -> UiLog {
    let file: io::Result<LogFile> = run.create_companion(Self::UI_LOG_SUFFIX);

    match file {
      Ok(file) => {
        log::info!("UI records logging to '{}'", file.path.display());

        UiLog::open(file, version, filter)
      }
      Err(error) => {
        log::warn!("UI records logging nowhere, no UI log file opening: {error}");

        UiLog::closed()
      }
    }
  }
}
