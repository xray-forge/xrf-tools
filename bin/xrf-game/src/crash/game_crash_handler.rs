use std::panic;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::SystemTime;

use xrf_game_platform::Platform;
use xrf_game_presentation::{GameRunContext, GameRunInfo};
use xrf_logging::{LogPanic, LogTimestamp};

use crate::crash::game_crash_report::GameCrashReport;
use crate::crash::game_crash_reports::GameCrashReports;

/// First panic of the process as logged, kept for the report, since later panics are often its echoes.
static FIRST_PANIC: OnceLock<String> = OnceLock::new();

/// Handles a run that ends in an error or a panic: saves a crash report and, in an attended run, shows a dialog with
/// the reason. An unattended run shows none, since a bridge's child or a scripted replay would wait on it forever.
pub struct GameCrashHandler {
  /// Whether a person watches the run, so the dialog shows.
  pub is_attended: bool,
  /// Context of the run, whose report the crash report holds.
  pub run: Arc<GameRunContext>,
  /// Store of the reports; `None` without a writable own directory.
  pub reports: Option<GameCrashReports>,
}

impl GameCrashHandler {
  /// Installs a panic hook that keeps the process's first panic for the report, and returns the handler for the run's
  /// end.
  ///
  /// Call it once, after the logger: the hook installed before still logs each panic. A build that aborts on panic runs
  /// nothing after the hooks, so there the hook itself handles the first panic, with the window still open.
  pub fn install(self) -> Arc<Self> {
    let handler: Arc<Self> = Arc::new(self);
    let aborting: Arc<Self> = Arc::clone(&handler);
    let logged = panic::take_hook();

    panic::set_hook(Box::new(move |info| {
      logged(info);

      // Only the first panic is captured, since resolving a backtrace is slow.
      if FIRST_PANIC.get().is_none()
        && FIRST_PANIC.set(LogPanic::capture(info).to_string()).is_ok()
        && cfg!(panic = "abort")
      {
        aborting.handle(None);
      }
    }));

    handler
  }

  /// Saves the report of a run that ended in `error`, or in a panic when `error` is `None`. An attended run then shows
  /// the dialog and waits until it closes. A report or dialog that fails is logged.
  pub fn handle(&self, error: Option<String>) {
    let info: &GameRunInfo = self.run.get_info();
    let report: GameCrashReport = GameCrashReport {
      error,
      panic: FIRST_PANIC.get().cloned(),
      run: self.run.create_report(),
      process: info.process,
      time: LogTimestamp::of_system_time(SystemTime::now()),
      log_file: info.paths.log.clone(),
    };

    // Flushed so that the report's copy of the log holds everything up to the crash.
    log::logger().flush();

    // Looked for now, since a run that started without settings may have saved some.
    let settings_file: Option<&Path> = info.paths.settings.as_deref().filter(|file| file.is_file());
    let directory: Option<PathBuf> =
      self
        .reports
        .as_ref()
        .and_then(|reports| match reports.write(&report, settings_file) {
          Ok(directory) => {
            log::info!("Crash report saved in '{}'", directory.display());
            Some(directory)
          }
          Err(error) => {
            log::error!("The crash report cannot be saved: {error}");
            None
          }
        });

    if !self.is_attended {
      return;
    }

    if let Err(error) = Platform::show_error(GameCrashReport::TITLE, &report.format_summary(directory.as_deref())) {
      log::error!("{error}");
    }
  }
}
