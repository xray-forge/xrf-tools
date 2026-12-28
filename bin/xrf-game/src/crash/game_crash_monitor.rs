use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::SystemTime;

use xrf_crash::{CrashCause, CrashMonitor, CrashMonitorHandler};
use xrf_error::{XrfError, XrfResult};
use xrf_game_platform::Platform;
use xrf_logging::LogTimestamp;

use crate::crash::game_crash_cause::GameCrashCause;
use crate::crash::game_crash_context::GameCrashContext;
use crate::crash::game_crash_event::GameCrashEvent;
use crate::crash::game_crash_message::GameCrashMessage;
use crate::crash::game_crash_report::GameCrashReport;
use crate::crash::game_crash_reports::GameCrashReports;

/// Crash monitor of a run, in a process of its own: this executable started again by the run's `GameCrashWatch`. It
/// saves the run's one crash report with its dump, and tells an attended run's player once the run is gone.
///
/// It has no log, so only the dialog tells of a report that cannot be saved.
#[derive(Default)]
pub(crate) struct GameCrashMonitor {
  watched: Mutex<Watched>,
}

#[derive(Default)]
struct Watched {
  /// Last context the run sent.
  context: Option<GameCrashContext>,
  /// First panic of the run, which it may have survived.
  panic: Option<String>,
  /// Whether the run said that it ended well.
  is_ended: bool,
  /// Time and directory of the run's dump, once one was asked for.
  dumped: Option<(LogTimestamp, PathBuf)>,
  /// Reason the dump is missing.
  dump_error: Option<String>,
  /// Whether the run has its report. A process that crashes while it ends gets no second one.
  is_reported: bool,
  /// Text for the player of an attended run.
  dialog: Option<String>,
}

impl GameCrashMonitor {
  /// Argument that starts the executable as a monitor. It is no part of the command line's reference.
  pub(crate) const FLAG: &'static str = "--crash-monitor";

  /// Serves the run that started this process as its monitor until the run's process is gone, then shows the crash
  /// dialog, if any, and returns the exit code. Returns `None` in every other process.
  ///
  /// Call it on the main thread, which macOS requires of a dialog.
  pub(crate) fn run() -> Option<ExitCode> {
    let socket: PathBuf = CrashMonitor::find_socket(Self::FLAG)?;
    let monitor: Arc<Self> = Arc::default();
    let served: XrfResult<()> = CrashMonitor::run(&socket, Arc::clone(&monitor));
    let shown: Result<(), String> = monitor
      .finish()
      .map_or(Ok(()), |text| Platform::show_error(GameCrashReport::TITLE, &text));

    Some(if served.is_ok() && shown.is_ok() {
      ExitCode::SUCCESS
    } else {
      ExitCode::FAILURE
    })
  }

  /// Ends the watch over a run that is gone, and returns the dialog's text, if one is due. A run that panicked and then
  /// vanished without a word is reported now; one that survived its panic and ended well loses its dump.
  pub(crate) fn finish(&self) -> Option<String> {
    let mut watched: MutexGuard<'_, Watched> = self.lock();

    if watched.panic.is_some() && !watched.is_reported {
      if !watched.is_ended {
        Self::save(&mut watched, GameCrashCause::Unexplained);
      } else if let Some((_, directory)) = watched.dumped.take() {
        let _ = xrf_fs::remove_dir_all(directory);
      }
    }

    watched.dialog.take()
  }

  fn lock(&self) -> MutexGuard<'_, Watched> {
    self.watched.lock().unwrap_or_else(PoisonError::into_inner)
  }

  /// Saves the report of a run that ended by `cause`, unless it has one.
  fn save(watched: &mut Watched, cause: GameCrashCause) {
    if watched.is_reported {
      return;
    }

    let Some(context) = watched.context.clone() else {
      return;
    };
    let report: GameCrashReport = GameCrashReport {
      cause,
      panic: watched.panic.clone(),
      context,
      time: watched
        .dumped
        .as_ref()
        .map_or_else(|| LogTimestamp::of_system_time(SystemTime::now()), |(time, _)| *time),
      dump_error: watched.dump_error.take(),
    };
    let directory: Option<PathBuf> = GameCrashReports::save(&report);

    watched.is_reported = true;
    watched.dialog = report
      .context
      .is_attended
      .then(|| report.format_summary(directory.as_deref()));
  }
}

impl CrashMonitorHandler for GameCrashMonitor {
  fn take_message(&self, message: Vec<u8>) {
    let Ok(message) = serde_json::from_slice::<GameCrashMessage>(&message) else {
      return;
    };
    let mut watched: MutexGuard<'_, Watched> = self.lock();

    watched.context = Some(message.context);

    match message.event {
      GameCrashEvent::Running => {}
      GameCrashEvent::Panicked(panic) => watched.panic = Some(panic),
      GameCrashEvent::Stopped(cause) => Self::save(&mut watched, cause),
      GameCrashEvent::Ended => watched.is_ended = true,
    }
  }

  fn place_dump(&self) -> XrfResult<PathBuf> {
    let mut watched: MutexGuard<'_, Watched> = self.lock();

    if watched.is_reported {
      return Err(XrfError::invalid("the run already has its crash report"));
    }

    let time: LogTimestamp = LogTimestamp::of_system_time(SystemTime::now());
    let context: &GameCrashContext = watched
      .context
      .as_ref()
      .ok_or_else(|| XrfError::not_found("the run crashed before it told of itself"))?;
    let reports: PathBuf = context
      .reports
      .clone()
      .ok_or_else(|| XrfError::not_found("the run has no directory for crash reports"))?;
    let directory: PathBuf = GameCrashReports::new(reports).get_crash_directory(time, context.process);
    let file: PathBuf = directory.join(GameCrashReports::DUMP_FILE);

    watched.dumped = Some((time, directory));

    Ok(file)
  }

  fn take_dump(&self, dump: XrfResult<PathBuf>) {
    self.lock().dump_error = dump.err().map(|error| error.to_string());
  }

  fn report_crash(&self, cause: CrashCause) {
    Self::save(&mut self.lock(), GameCrashCause::Native(cause.to_string()));
  }
}
