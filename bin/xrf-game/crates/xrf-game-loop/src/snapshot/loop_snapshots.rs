use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use crate::clock::loop_clock::LoopClock;
use crate::snapshot::loop_frame::LoopFrame;
use crate::snapshot::loop_pace::LoopPace;
use crate::snapshot::loop_read::LoopRead;
use crate::snapshot::loop_status::LoopStatus;
use crate::snapshot::published_frame::PublishedFrame;
use crate::timing::loop_timings::LoopTimings;

/// Loop output for presentation: the last two frames, status, pace, awaited command and tick costs.
///
/// Frames are shared rather than copied. Locks are held only to clone two handles or copy a few span costs.
#[derive(Debug)]
pub struct LoopSnapshots<F> {
  /// Time between the loop's ticks.
  step: Duration,
  frames: Mutex<[Option<PublishedFrame<F>>; 2]>,
  status: Mutex<LoopStatus>,
  pace: Mutex<LoopPace>,
  awaited: Mutex<Option<String>>,
  timings: Mutex<LoopTimings>,
}

impl<F> Default for LoopSnapshots<F> {
  /// Creates the snapshots of a loop at the default tick rate.
  fn default() -> Self {
    Self::new(LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE).get_step())
  }
}

impl<F> LoopSnapshots<F> {
  /// Creates the snapshots of a loop ticking every `step`, before its first frame.
  pub fn new(step: Duration) -> Self {
    Self {
      step,
      frames: Mutex::new([None, None]),
      status: Mutex::new(LoopStatus::Running),
      pace: Mutex::new(LoopPace::Running),
      awaited: Mutex::new(None),
      timings: Mutex::new(LoopTimings::default()),
    }
  }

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

  /// Returns what to draw at `now`, one tick behind the latest frame; `None` before the first.
  ///
  /// A late tick or a pause holds the latest frame. The pace is read under the frames' lock, so both match.
  pub fn read(&self, now: Instant) -> Option<LoopRead<F>> {
    let frames = self.lock_frames();
    let (is_paused, is_running): (bool, bool) = {
      let pace = self.pace.lock().unwrap_or_else(PoisonError::into_inner);

      (pace.is_paused(), pace.is_running())
    };
    let [previous, latest] = frames.clone();

    drop(frames);

    let latest: PublishedFrame<F> = latest?;
    let previous: PublishedFrame<F> = previous.unwrap_or_else(|| latest.clone());
    let step: Duration = latest.at.saturating_duration_since(previous.at);
    let alpha: f32 = if is_paused || step.is_zero() {
      1.0
    } else {
      (now.saturating_duration_since(latest.at).as_secs_f32() / step.as_secs_f32()).min(1.0)
    };
    let held_at: Option<Duration> = (!is_running).then(|| self.get_time_of(latest.frame.tick));
    let drawn_time: Duration = held_at.unwrap_or_else(|| {
      let from: Duration = self.get_time_of(previous.frame.tick);

      from + self.get_time_of(latest.frame.tick).saturating_sub(from).mul_f32(alpha)
    });

    Some(LoopRead {
      previous: previous.frame,
      latest: latest.frame,
      alpha,
      latest_at: latest.at,
      is_paused,
      held_at,
      drawn_time,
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

  /// Returns whether the loop is held at a tick with no step running.
  ///
  /// Drawing code reads [`LoopRead::is_paused`] instead, which matches its frames.
  pub fn is_paused(&self) -> bool {
    self.pace.lock().unwrap_or_else(PoisonError::into_inner).is_paused()
  }

  /// Returns the name of the command the replay waits for (`GameLoop::supply`) at its current tick; `None` when it
  /// waits for none.
  pub fn get_awaited(&self) -> Option<String> {
    self.awaited.lock().unwrap_or_else(PoisonError::into_inner).clone()
  }

  /// Returns the loop time at `tick`: that many steps from tick 0.
  pub fn get_time_of(&self, tick: u64) -> Duration {
    let nanoseconds: u128 = self.step.as_nanos() * u128::from(tick);

    Duration::from_nanos(u64::try_from(nanoseconds).unwrap_or(u64::MAX))
  }

  /// Returns the last published tick costs.
  ///
  /// All spans are listed from the start. Latest times appear with the first tick, means and worsts with the first full
  /// window.
  pub fn get_timings(&self) -> LoopTimings {
    self.timings.lock().unwrap_or_else(PoisonError::into_inner).clone()
  }

  /// Publishes the current pace.
  pub(crate) fn set_pace(&self, pace: LoopPace) {
    *self.pace.lock().unwrap_or_else(PoisonError::into_inner) = pace;
  }

  /// Publishes the name of the command the replay waits for; `None` for none.
  pub(crate) fn set_awaited(&self, awaited: Option<String>) {
    *self.awaited.lock().unwrap_or_else(PoisonError::into_inner) = awaited;
  }

  /// Publishes tick costs by copying into the previous values, so ticks do not allocate.
  pub(crate) fn set_timings(&self, timings: &LoopTimings) {
    self
      .timings
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .clone_from(timings);
  }

  /// Records and logs the fault that stops the loop at `tick`, told by `message`.
  pub(crate) fn fault(&self, tick: u64, message: String) {
    log::error!("Game loop faulted at tick {tick} and steps no further: {message}");
    self.end(LoopStatus::Faulted { tick, message });
  }

  /// Records that the loop stopped and clears the awaited command, keeping a fault recorded earlier.
  pub(crate) fn end(&self, status: LoopStatus) {
    self.set_awaited(None);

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
