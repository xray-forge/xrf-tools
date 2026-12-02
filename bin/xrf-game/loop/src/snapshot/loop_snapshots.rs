use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use crate::snapshot::loop_frame::LoopFrame;
use crate::snapshot::loop_pace::LoopPace;
use crate::snapshot::loop_read::LoopRead;
use crate::snapshot::loop_status::LoopStatus;
use crate::snapshot::published_frame::PublishedFrame;
use crate::timing::loop_timings::LoopTimings;

/// Simulation output for presentation to sample: the last two frames, shared rather than copied, plus loop status, pace
/// and tick costs. Locks are held only to clone two handles or copy a few span costs.
#[derive(Debug)]
pub struct LoopSnapshots<F> {
  frames: Mutex<[Option<PublishedFrame<F>>; 2]>,
  status: Mutex<LoopStatus>,
  pace: Mutex<LoopPace>,
  timings: Mutex<LoopTimings>,
}

impl<F> Default for LoopSnapshots<F> {
  fn default() -> Self {
    Self {
      frames: Mutex::new([None, None]),
      status: Mutex::new(LoopStatus::Running),
      pace: Mutex::new(LoopPace::Running),
      timings: Mutex::new(LoopTimings::default()),
    }
  }
}

impl<F> LoopSnapshots<F> {
  /// Publishes the frame of the tick due at `at`, keeping the previous one.
  pub fn publish(&self, at: Instant, frame: LoopFrame<F>) {
    let mut frames = self.lock_frames();

    frames[0] = frames[1].take();
    frames[1] = Some(PublishedFrame {
      at,
      frame: Arc::new(frame),
    });
  }

  /// Returns the latest frame; `None` before the first.
  pub fn get_latest(&self) -> Option<Arc<LoopFrame<F>>> {
    self.read_frames()[1]
      .as_ref()
      .map(|published| Arc::clone(&published.frame))
  }

  /// Returns what to draw at `now`, one tick behind the latest so it always falls between two frames. Late ticks hold
  /// the latest frame, and a single frame is drawn as is.
  pub fn read(&self, now: Instant) -> Option<LoopRead<F>> {
    let [previous, latest] = self.read_frames();
    let latest: PublishedFrame<F> = latest?;
    let Some(previous) = previous else {
      return Some(LoopRead {
        previous: Arc::clone(&latest.frame),
        latest: latest.frame,
        alpha: 1.0,
        latest_at: latest.at,
      });
    };
    let step: Duration = latest.at.saturating_duration_since(previous.at);
    let alpha: f32 = if step.is_zero() {
      1.0
    } else {
      (now.saturating_duration_since(latest.at).as_secs_f32() / step.as_secs_f32()).min(1.0)
    };

    Some(LoopRead {
      previous: previous.frame,
      latest: latest.frame,
      alpha,
      latest_at: latest.at,
    })
  }

  /// Returns whether the loop still steps.
  pub fn get_status(&self) -> LoopStatus {
    self.status.lock().unwrap_or_else(PoisonError::into_inner).clone()
  }

  /// Returns the last published pace.
  pub fn get_pace(&self) -> LoopPace {
    self.pace.lock().unwrap_or_else(PoisonError::into_inner).clone()
  }

  /// Returns whether the loop is held at a tick with no step running; the latest tick is then drawn without
  /// interpolation.
  pub fn is_paused(&self) -> bool {
    self.pace.lock().unwrap_or_else(PoisonError::into_inner).is_paused()
  }

  /// Returns the last published tick costs: every span named from the start, latest times from the first tick, and
  /// means and worsts from the first full window.
  pub fn get_timings(&self) -> LoopTimings {
    self.timings.lock().unwrap_or_else(PoisonError::into_inner).clone()
  }

  /// Publishes the current pace.
  pub(crate) fn set_pace(&self, pace: LoopPace) {
    *self.pace.lock().unwrap_or_else(PoisonError::into_inner) = pace;
  }

  /// Publishes tick costs by copying into the previous values, so ticks do not allocate.
  pub(crate) fn set_timings(&self, timings: &LoopTimings) {
    self
      .timings
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .clone_from(timings);
  }

  /// Records that the loop stopped stepping, unless a fault was recorded first.
  pub(crate) fn end(&self, status: LoopStatus) {
    let mut current = self.status.lock().unwrap_or_else(PoisonError::into_inner);

    if *current == LoopStatus::Running {
      *current = status;
    }
  }

  fn read_frames(&self) -> [Option<PublishedFrame<F>>; 2] {
    self.lock_frames().clone()
  }

  fn lock_frames(&self) -> MutexGuard<'_, [Option<PublishedFrame<F>>; 2]> {
    self.frames.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
