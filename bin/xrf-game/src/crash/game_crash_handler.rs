use std::panic;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use xrf_game_platform::Platform;
use xrf_game_presentation::GameRunContext;
use xrf_logging::{LogPanic, LogTimestamp};

use crate::crash::game_crash_cause::GameCrashCause;
use crate::crash::game_crash_context::GameCrashContext;
use crate::crash::game_crash_event::GameCrashEvent;
use crate::crash::game_crash_report::GameCrashReport;
use crate::crash::game_crash_reports::GameCrashReports;
use crate::crash::game_crash_watch::GameCrashWatch;
use crate::crash::game_first_panic::GameFirstPanic;

/// First panic of the process, for the report.
static FIRST_PANIC: GameFirstPanic = GameFirstPanic::new();

/// Reports a run that ends in an error or a panic, through its crash monitor. A run without one saves its report and
/// shows its dialog itself.
pub struct GameCrashHandler {
  /// Whether a person watches the run, so the dialog shows.
  pub is_attended: bool,
  /// Context of the run, whose report the crash report holds.
  pub run: Arc<GameRunContext>,
  /// Connection to the run's monitor; `None` in a run that plays no game.
  pub(crate) watch: Option<GameCrashWatch>,
}

impl GameCrashHandler {
  /// Time a thread's panic waits for the report of the first, above the three calls that the monitor may take 10 s for
  /// each.
  const REPORT_LIMIT: Duration = Duration::from_secs(40);

  /// Installs a panic hook that tells the monitor of the process's first panic and has it dump the run, and returns the
  /// handler for the run's end.
  ///
  /// Call it once, after the logger: the hook installed before still logs each panic, but the first only once the
  /// monitor has it, since a stuck thread may hold the log. A build that aborts on panic runs nothing after the hooks,
  /// so there the hook itself reports the first panic, and later ones wait for it, as the first to leave the hook ends
  /// the process.
  pub fn install(self) -> Arc<Self> {
    let handler: Arc<Self> = Arc::new(self);
    let hooked: Arc<Self> = Arc::clone(&handler);
    let logged = panic::take_hook();

    panic::set_hook(Box::new(move |info| {
      let is_first: bool = FIRST_PANIC.claim();

      if is_first {
        hooked.take_panic(FIRST_PANIC.keep(LogPanic::capture(info).to_string()));
      }

      logged(info);

      if is_first {
        if cfg!(panic = "abort") {
          hooked.stop(GameCrashCause::Panic);
        }

        FIRST_PANIC.finish();
      } else if cfg!(panic = "abort") {
        FIRST_PANIC.wait(Self::REPORT_LIMIT);
      }
    }));

    handler
  }

  /// Tells the monitor of the first `panic`, then has it dump the run while the panicked thread's stack is whole. The
  /// monitor reports the panic even if the run ends without another word.
  fn take_panic(&self, panic: &str) {
    if let Some(watch) = &self.watch
      && let Err(error) = watch
        .tell(GameCrashEvent::Panicked(String::from(panic)))
        .and_then(|()| watch.request_dump())
    {
      FIRST_PANIC.keep_dump_error(error.to_string());
    }
  }

  /// Returns whether a thread of the process has panicked, though the run may have gone on.
  pub fn has_panicked(&self) -> bool {
    FIRST_PANIC.get().is_some()
  }

  /// Ends the watch over a run that ended well, or by an error that is no crash.
  pub fn finish(&self) {
    if let Some(watch) = &self.watch {
      watch.finish();
    }
  }

  /// Reports a run that ended by `cause`. The monitor shows an attended run's dialog once this process is gone; without
  /// a monitor it shows here, and this waits until it closes.
  pub fn stop(&self, cause: GameCrashCause) {
    if let Some(watch) = &self.watch {
      match watch.tell(GameCrashEvent::Stopped(cause.clone())) {
        Ok(()) => {
          log::info!("The crash monitor reports the run's end");

          return;
        }
        Err(error) => log::warn!("The run reports its end itself: {error}"),
      }
    }

    let report: GameCrashReport = GameCrashReport {
      cause,
      panic: FIRST_PANIC.get().map(String::from),
      context: GameCrashContext::of_run(&self.run, self.is_attended),
      time: LogTimestamp::of_system_time(SystemTime::now()),
      dump_error: FIRST_PANIC.get_dump_error().map(String::from),
    };
    let directory: Option<PathBuf> = GameCrashReports::save(&report);

    if self.is_attended
      && let Err(error) = Platform::show_error(GameCrashReport::TITLE, &report.format_summary(directory.as_deref()))
    {
      log::error!("{error}");
    }
  }
}
