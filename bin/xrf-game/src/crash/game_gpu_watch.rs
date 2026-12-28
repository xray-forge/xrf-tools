use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Instant, SystemTime};

use xrf_game_presentation::GameRunContext;
use xrf_logging::LogTimestamp;
use xrf_renderer_contract::{RenderDeviceLoss, RenderDeviceReport, RenderDeviceSink};

use crate::crash::game_crash_cause::GameCrashCause;
use crate::crash::game_crash_context::GameCrashContext;
use crate::crash::game_crash_report::GameCrashReport;
use crate::crash::game_crash_reports::GameCrashReports;
use crate::crash::game_gpu_loss::GameGpuLoss;
use crate::crash::game_gpu_loss_end::GameGpuLossEnd;

/// Watch over a run's GPU, which saves a report of each loss.
///
/// The run goes on, so it writes the report itself rather than its monitor, and no dialog tells of it.
pub(crate) struct GameGpuWatch {
  run: Arc<GameRunContext>,
  watched: Mutex<Watched>,
}

#[derive(Default)]
struct Watched {
  /// Losses reported so far.
  count: usize,
  /// Last loss with its time and report, until the renderer can draw again.
  lost: Option<(Instant, GameGpuLoss, GameCrashReport)>,
}

impl GameGpuWatch {
  /// Losses reported of a run. A run that keeps losing its GPU tells nothing new.
  pub(crate) const MOST: usize = 3;

  /// Creates the watch over the GPU of `run`.
  pub(crate) fn new(run: Arc<GameRunContext>) -> Self {
    Self {
      run,
      watched: Mutex::default(),
    }
  }

  fn lock(&self) -> MutexGuard<'_, Watched> {
    self.watched.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

impl RenderDeviceSink for GameGpuWatch {
  /// Ignores the device in use, which comes before the renderer can draw on it.
  fn send(&self, _device: Option<&RenderDeviceReport>) {}

  fn lose(&self, loss: &RenderDeviceLoss) {
    let lost: Instant = Instant::now();
    let mut watched: MutexGuard<'_, Watched> = self.lock();

    if watched.count == Self::MOST {
      return;
    }

    watched.count += 1;

    let loss: GameGpuLoss = GameGpuLoss::of(loss, watched.count);
    let report: GameCrashReport = GameCrashReport {
      cause: GameCrashCause::GpuLost(loss.clone()),
      panic: None,
      context: GameCrashContext::of_run(&self.run, false),
      time: LogTimestamp::of_system_time(SystemTime::now()),
      dump_error: None,
    };

    log::error!("{loss}");
    GameCrashReports::save(&report);
    watched.lost = Some((lost, loss, report));
  }

  /// Tells the end of the last loss in its report. The report is copied the log again, which tells more of a failure.
  fn start(&self, outcome: Result<(), &str>) {
    let mut watched: MutexGuard<'_, Watched> = self.lock();
    let Some((lost, loss, report)) = &mut watched.lost else {
      return;
    };

    loss.end = Some(match outcome {
      Ok(()) => GameGpuLossEnd::Restarted {
        milliseconds: u64::try_from(lost.elapsed().as_millis()).unwrap_or(u64::MAX),
      },
      Err(reason) => GameGpuLossEnd::Failed {
        reason: String::from(reason),
      },
    });
    report.cause = GameCrashCause::GpuLost(loss.clone());
    GameCrashReports::save(report);

    if outcome.is_ok() {
      watched.lost = None;
    }
  }
}
