use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::SystemTime;

use xrf_collections::VecDeque;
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
use crate::crash::game_dump_subject::GameDumpSubject;
use crate::crash::game_freeze::GameFreeze;
use crate::crash::game_freeze_end::GameFreezeEnd;

/// Crash monitor of a run, in a process of its own: this executable started again by the run's `GameCrashWatch`. It
/// saves the run's one crash report with its dump, and tells an attended run's player once the run is gone. A freeze
/// has a report of its own, which the player is not told of, since the run may go on.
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
  /// Report of the freeze that lasts.
  freeze: Option<GameCrashReport>,
  /// Subjects of the dumps that the run is about to ask for, in the order it told of them.
  awaited: VecDeque<GameDumpSubject>,
  /// Subject of the dump being written.
  written: Option<GameDumpSubject>,
  /// Time and directory of the panic's dump, once it was asked for.
  dumped: Option<(LogTimestamp, PathBuf)>,
  /// Reason the panic's dump is missing.
  dump_error: Option<String>,
  /// Crash report of the run, once it is saved. A process that crashes while it ends gets no second one.
  report: Option<GameCrashReport>,
  /// Text for the player of an attended run.
  dialog: Option<String>,
}

impl GameCrashMonitor {
  /// Told of a dump until it is whole, so that a report left at that says why it has none.
  const UNFINISHED_DUMP: &'static str = "it was not finished";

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

    if watched.panic.is_some() && watched.report.is_none() {
      if !watched.is_ended {
        Self::save(&mut watched, GameCrashCause::Unexplained);
      } else if let Some((_, directory)) = watched.dumped.take() {
        let _ = xrf_fs::remove_dir_all(directory);
      }
    }

    let end: GameFreezeEnd = if watched.report.is_some() {
      GameFreezeEnd::Crashed
    } else if watched.is_ended {
      GameFreezeEnd::Ended
    } else {
      GameFreezeEnd::Unexplained
    };

    Self::end_freeze(&mut watched, end);

    watched.dialog.take()
  }

  fn lock(&self) -> MutexGuard<'_, Watched> {
    self.watched.lock().unwrap_or_else(PoisonError::into_inner)
  }

  /// Tells the `end` of the freeze in its report, if one lasts.
  fn end_freeze(watched: &mut Watched, end: GameFreezeEnd) {
    if let Some(mut report) = watched.freeze.take() {
      if let GameCrashCause::Frozen(freeze) = &mut report.cause {
        freeze.end = Some(end);
      }

      GameCrashReports::save(&report);
    }
  }

  /// Creates the report of the run by `cause`, once the run has told of itself.
  fn create_report(watched: &Watched, cause: GameCrashCause) -> Option<GameCrashReport> {
    Some(GameCrashReport {
      cause,
      panic: watched.panic.clone(),
      context: watched.context.clone()?,
      time: LogTimestamp::of_system_time(SystemTime::now()),
      dump_error: None,
    })
  }

  /// Notes the threads of the `freeze` that lasts, as they are now, in its report.
  fn update_freeze(watched: &mut Watched, freeze: GameFreeze) {
    if let Some(report) = &mut watched.freeze {
      report.cause = GameCrashCause::Frozen(freeze);
      GameCrashReports::save(report);
    }
  }

  /// Saves the report of a run that ended by `cause`, unless it has one.
  fn save(watched: &mut Watched, cause: GameCrashCause) {
    if watched.report.is_some() {
      return;
    }

    let Some(mut report) = Self::create_report(watched, cause) else {
      return;
    };

    // In the directory of the dump.
    if let Some((time, _)) = &watched.dumped {
      report.time = *time;
    }

    report.dump_error = watched.dump_error.take();

    Self::keep(watched, report);
  }

  /// Saves `report` as the run's one, with the player's text if a person watches.
  fn keep(watched: &mut Watched, report: GameCrashReport) {
    let directory: Option<PathBuf> = GameCrashReports::save(&report);

    watched.dialog = report
      .context
      .is_attended
      .then(|| report.format_summary(directory.as_deref()));
    watched.report = Some(report);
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
      GameCrashEvent::Frozen(freeze) => {
        watched.freeze = Self::create_report(&watched, GameCrashCause::Frozen(freeze));
        watched.awaited.push_back(GameDumpSubject::Freeze);

        // Saved before the dump, in case it never ends.
        if let Some(report) = &mut watched.freeze {
          report.dump_error = Some(String::from(Self::UNFINISHED_DUMP));
          GameCrashReports::save(report);
        }
      }
      GameCrashEvent::Spread(freeze) => Self::update_freeze(&mut watched, freeze),
      GameCrashEvent::Unfrozen { seconds } => Self::end_freeze(&mut watched, GameFreezeEnd::Recovered { seconds }),
      GameCrashEvent::Panicked(panic) => {
        watched.panic = Some(panic);
        watched.dump_error = Some(String::from(Self::UNFINISHED_DUMP));
        watched.awaited.push_back(GameDumpSubject::Panic);
      }
      GameCrashEvent::Stopped(cause) => Self::save(&mut watched, cause),
      GameCrashEvent::Ended => watched.is_ended = true,
    }
  }

  /// Saves the crash's report before its dump, in case the dump never ends.
  fn report_crash(&self, cause: CrashCause) {
    let mut watched: MutexGuard<'_, Watched> = self.lock();

    if watched.report.is_some() {
      return;
    }

    let Some(mut report) = Self::create_report(&watched, GameCrashCause::Native(cause.to_string())) else {
      return;
    };

    report.dump_error = Some(String::from(Self::UNFINISHED_DUMP));

    // A panic that the run survived until this crash is told in the crash's report, so its own dump goes.
    if let Some((time, survived)) = watched.dumped.take()
      && time.format_file_stamp() != report.time.format_file_stamp()
    {
      let _ = xrf_fs::remove_dir_all(survived);
    }

    watched.awaited.push_front(GameDumpSubject::Crash);
    Self::keep(&mut watched, report);
  }

  fn place_dump(&self, is_crash: bool) -> XrfResult<PathBuf> {
    let mut watched: MutexGuard<'_, Watched> = self.lock();
    let subject: GameDumpSubject = watched
      .awaited
      .pop_front_if(|subject| (*subject == GameDumpSubject::Crash) == is_crash)
      .ok_or_else(|| XrfError::invalid("the run told of nothing that the dump is of"))?;

    watched.written = Some(subject);

    let time: LogTimestamp = LogTimestamp::of_system_time(SystemTime::now());
    let context: &GameCrashContext = watched
      .context
      .as_ref()
      .ok_or_else(|| XrfError::not_found("the run asked for a dump before it told of itself"))?;
    let reports: GameCrashReports = GameCrashReports::new(
      context
        .reports
        .clone()
        .ok_or_else(|| XrfError::not_found("the run has no directory for crash reports"))?,
    );
    let report: Option<&GameCrashReport> = match subject {
      GameDumpSubject::Crash => watched.report.as_ref(),
      GameDumpSubject::Freeze => watched.freeze.as_ref(),
      GameDumpSubject::Panic => None,
    };
    let directory: PathBuf = match report {
      Some(report) => reports.get_report_directory(report),
      None => {
        let directory: PathBuf = reports.get_crash_directory(time, context.process);

        watched.dumped = Some((time, directory.clone()));

        directory
      }
    };

    Ok(directory.join(GameCrashReports::DUMP_FILE))
  }

  fn take_dump(&self, dump: XrfResult<PathBuf>) {
    let mut watched: MutexGuard<'_, Watched> = self.lock();
    let error: Option<String> = dump.err().map(|error| error.to_string());
    let report: Option<&mut GameCrashReport> = match watched.written.take() {
      Some(GameDumpSubject::Crash) => watched.report.as_mut(),
      Some(GameDumpSubject::Freeze) => watched.freeze.as_mut(),
      Some(GameDumpSubject::Panic) => {
        watched.dump_error = error;

        return;
      }
      None => None,
    };

    if let Some(report) = report {
      report.dump_error = error;
      GameCrashReports::save(report);
    }
  }
}
