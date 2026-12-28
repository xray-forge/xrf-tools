use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::SystemTime;

use xrf_crash::{CrashCause, CrashMonitor, CrashMonitorHandler};
use xrf_error::{XrfError, XrfResult};
use xrf_logging::LogTimestamp;

use crate::crash::game_crash_cause::GameCrashCause;
use crate::crash::game_crash_context::GameCrashContext;
use crate::crash::game_crash_report::GameCrashReport;
use crate::crash::game_crash_reports::GameCrashReports;

/// Crash monitor of a run, in a process of its own: this executable started again by the run's `GameCrashWatch`. It
/// saves the report and dump of a native crash, and the dump of a panic the run reports itself.
///
/// It has no log, so a report that cannot be saved is lost.
#[derive(Default)]
pub(crate) struct GameCrashMonitor {
  watched: Mutex<Watched>,
}

#[derive(Default)]
struct Watched {
  /// Last context the run sent.
  context: Option<GameCrashContext>,
  /// Time of the native crash whose dump is being written.
  crashed_at: Option<LogTimestamp>,
}

impl GameCrashMonitor {
  /// Argument that starts the executable as a monitor. It is no part of the command line's reference.
  pub(crate) const FLAG: &'static str = "--crash-monitor";

  /// Serves the run that started this process as its monitor until the run ends, and returns the exit code. Returns
  /// `None` in every other process.
  pub(crate) fn run() -> Option<ExitCode> {
    let socket: PathBuf = CrashMonitor::find_socket(Self::FLAG)?;

    Some(match CrashMonitor::run(&socket, Self::default()) {
      Ok(()) => ExitCode::SUCCESS,
      Err(_) => ExitCode::FAILURE,
    })
  }

  fn lock(&self) -> MutexGuard<'_, Watched> {
    self.watched.lock().unwrap_or_else(PoisonError::into_inner)
  }

  /// Formats the cause of a native crash, with the reason its dump is missing.
  fn format_cause(cause: Option<CrashCause>, dump: XrfResult<PathBuf>) -> String {
    let cause: String = cause.map_or_else(|| String::from("cause not known"), |cause| cause.to_string());

    match dump {
      Ok(_) => cause,
      Err(error) => format!("{cause}; no dump was saved: {error}"),
    }
  }
}

impl CrashMonitorHandler for GameCrashMonitor {
  fn take_context(&self, context: Vec<u8>) {
    if let Ok(context) = serde_json::from_slice(&context) {
      self.lock().context = Some(context);
    }
  }

  fn place_dump(&self) -> XrfResult<PathBuf> {
    let time: LogTimestamp = LogTimestamp::of_system_time(SystemTime::now());
    let mut watched: MutexGuard<'_, Watched> = self.lock();

    watched.crashed_at = Some(time);

    let context: &GameCrashContext = watched
      .context
      .as_ref()
      .ok_or_else(|| XrfError::not_found("the run crashed before it told of itself"))?;
    let reports: PathBuf = context
      .reports
      .clone()
      .ok_or_else(|| XrfError::not_found("the run has no directory for crash reports"))?;

    Ok(
      GameCrashReports::new(reports)
        .get_crash_directory(time, context.process)
        .join(GameCrashReports::DUMP_FILE),
    )
  }

  fn report_crash(&self, cause: Option<CrashCause>, dump: XrfResult<PathBuf>) {
    let mut watched: MutexGuard<'_, Watched> = self.lock();
    let time: LogTimestamp = watched
      .crashed_at
      .take()
      .unwrap_or_else(|| LogTimestamp::of_system_time(SystemTime::now()));
    let Some(context) = watched.context.clone() else {
      return;
    };

    drop(watched);

    let Some(reports) = context.reports else {
      return;
    };
    let settings_file: Option<&Path> = context.settings_file.as_deref().filter(|file| file.is_file());
    let report: GameCrashReport = GameCrashReport {
      cause: GameCrashCause::Native(Self::format_cause(cause, dump)),
      panic: None,
      run: context.run,
      process: context.process,
      time,
      log_file: context.log_file,
    };

    let _ = GameCrashReports::new(reports).write(&report, settings_file);
  }
}
