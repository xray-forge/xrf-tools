use std::panic;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use std::time::SystemTime;

use xrf_game_platform::Platform;
use xrf_logging::{LogPanic, LogTimestamp, ProcessStart};

use crate::crash::game_crash_report::GameCrashReport;
use crate::crash::game_crash_reports::GameCrashReports;

/// First panic of the process as logged, kept for the report, since later panics are often its echoes.
static FIRST_PANIC: OnceLock<String> = OnceLock::new();

/// Handles a run that ends in an error or a panic: saves a crash report and, in an attended run, shows a dialog with
/// the reason. An unattended run shows none, since a bridge's child or a scripted replay would wait on it forever.
pub struct GameCrashHandler {
  /// Whether a person watches the run, so the dialog shows.
  pub is_attended: bool,
  /// Game version.
  pub version: &'static str,
  /// The run's log file, copied into the report.
  pub log_file: Option<PathBuf>,
  /// The settings file the run read, copied into the report.
  pub settings_file: Option<PathBuf>,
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
    let report: GameCrashReport = GameCrashReport {
      error,
      panic: FIRST_PANIC.get().cloned(),
      version: String::from(self.version),
      // `args` would panic on an argument that is not UTF-8, and this may run inside the panic hook.
      command_line: std::env::args_os()
        .map(|argument| argument.to_string_lossy().into_owned())
        .collect(),
      process: std::process::id(),
      time: LogTimestamp::of_system_time(SystemTime::now()),
      uptime: ProcessStart::get_uptime(),
      log_file: self.log_file.clone(),
    };

    // Flushed so that the report's copy of the log holds everything up to the crash.
    log::logger().flush();

    let directory: Option<PathBuf> =
      self
        .reports
        .as_ref()
        .and_then(|reports| match reports.write(&report, self.settings_file.as_deref()) {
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
