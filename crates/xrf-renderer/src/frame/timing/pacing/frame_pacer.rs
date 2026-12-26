use std::time::{Duration, Instant};

use crate::frame::timing::pacing::frame_pacing::FramePacing;

/// Schedules the start and present of frames under a frame rate limit.
///
/// Frames are presented at due times one interval apart, so uneven work does not move them. A frame starts ahead of its
/// due time by a lead, the recent slowest start-to-ready time plus the pacing's margin, which keeps the wait before the
/// present short.
#[derive(Debug, Default)]
pub(crate) struct FramePacer {
  /// Due present time of the current frame; `None` without a limit.
  due: Option<Instant>,
  /// Start time of the current frame.
  begun: Option<Instant>,
  /// Time a frame starts ahead of its due present.
  lead: Duration,
  pacing: FramePacing,
}

impl FramePacer {
  /// Margin added to the lead under `FramePacing::Present`, which also covers a late wake.
  pub(crate) const MARGIN: Duration = Duration::from_millis(1);
  /// Margin added to the lead under `FramePacing::LowLatency`, whose start is spun out exactly, so it covers only the
  /// spread of the work and the present's own wake.
  pub(crate) const LOW_LATENCY_MARGIN: Duration = Duration::from_micros(250);
  /// Factor the lead decays by each frame, so a slow frame affects it for a second or two.
  pub(crate) const LEAD_KEPT: f32 = 0.995;
  /// Final part of a wait that is spun rather than slept, since a sleep can wake up to this late.
  pub(crate) const SPUN: Duration = Duration::from_micros(1500);

  /// Sets the pacing from the next frame on.
  pub(crate) fn set_pacing(&mut self, pacing: FramePacing) {
    self.pacing = pacing;
  }

  /// Returns when the thread should wake for the next frame, or `None` without a limit or before the first frame.
  ///
  /// Under low latency it wakes earlier, so that `wait_for_start` can wait out the rest exactly.
  pub(crate) fn get_start(&self, interval: Option<Duration>) -> Option<Instant> {
    let start: Instant = self.get_due_start(interval)?;
    let early: Duration = match self.pacing {
      FramePacing::Present => Duration::ZERO,
      FramePacing::LowLatency => Self::SPUN + Self::MARGIN,
    };

    Some(start.checked_sub(early).unwrap_or(start))
  }

  /// Returns the due present time of the current frame, or `None` without a limit.
  #[cfg(test)]
  pub(crate) fn get_due(&self) -> Option<Instant> {
    self.due
  }

  #[cfg(test)]
  pub(crate) fn get_lead(&self) -> Duration {
    self.lead
  }

  /// Waits until the next frame should start under low-latency pacing with a limit; returns at once otherwise.
  pub(crate) fn wait_for_start(&self, interval: Option<Duration>) {
    if self.pacing != FramePacing::LowLatency {
      return;
    }

    if let Some(start) = self.get_due_start(interval) {
      Self::wait_until(start);
    }
  }

  /// Begins a frame at `now`, due one interval after the last frame's due time and never before `now`.
  ///
  /// Counting from the last due time keeps a late start from delaying every later frame.
  pub(crate) fn begin(&mut self, now: Instant, interval: Option<Duration>) {
    self.begun = Some(now);
    self.due = interval.map(|interval| self.due.map_or(now, |due| due + interval).max(now));
  }

  /// Records that the current frame is ready to present and updates the lead from the time it took.
  pub(crate) fn note_ready(&mut self) {
    let took: Duration = self.begun.map_or(Duration::ZERO, |begun| begun.elapsed());
    let margin: Duration = match self.pacing {
      FramePacing::Present => Self::MARGIN,
      FramePacing::LowLatency => Self::LOW_LATENCY_MARGIN,
    };

    self.lead = (took + margin).max(self.lead.mul_f32(Self::LEAD_KEPT));
  }

  /// Waits until the current frame's due present time.
  pub(crate) fn wait_for_present(&self) {
    if let Some(due) = self.due {
      Self::wait_until(due);
    }
  }

  /// Returns when the next frame should start, or `None` without a limit or before the first frame.
  fn get_due_start(&self, interval: Option<Duration>) -> Option<Instant> {
    let due: Instant = self.due? + interval?;

    Some(due.checked_sub(self.lead).unwrap_or(due))
  }

  /// Waits until `due`, sleeping until `SPUN` is left and then spinning, since a sleep wakes late. The spin yields to
  /// other threads.
  fn wait_until(due: Instant) {
    loop {
      let left: Duration = due.saturating_duration_since(Instant::now());

      if left.is_zero() {
        return;
      }

      match left.checked_sub(Self::SPUN) {
        Some(sleep) if !sleep.is_zero() => std::thread::sleep(sleep),
        _ => std::thread::yield_now(),
      }
    }
  }
}
