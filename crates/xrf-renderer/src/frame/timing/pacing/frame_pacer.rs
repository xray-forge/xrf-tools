use std::time::{Duration, Instant};

use crate::frame::timing::pacing::frame_pacing::FramePacing;

/// When a limited frame rate starts and presents its frames. Each is presented at a due time kept in step at the
/// interval, waiting out what is left of it once its work is done, so how long the work took does not move when it is
/// shown; and each is started a lead ahead of its due, the recent slowest start-to-ready time and a margin, so the wait
/// before it presents stays short. How exactly the start is kept, and so how long the margin is, is its pacing's.
#[derive(Debug, Default)]
pub(crate) struct FramePacer {
  /// When the frame drawn now is due to present, none without a limit.
  due: Option<Instant>,
  /// When the frame drawn now began.
  begun: Option<Instant>,
  /// How far ahead of its due a frame starts.
  lead: Duration,
  pacing: FramePacing,
}

impl FramePacer {
  /// What a frame paced at the present starts ahead of its slowest recent start-to-ready time by, which also takes in a
  /// start woken late.
  pub(crate) const MARGIN: Duration = Duration::from_millis(1);
  /// What a low-latency frame starts ahead of its slowest recent start-to-ready time by: its start is spun out exactly,
  /// so the margin takes in only its work's spread and the present's own wake.
  pub(crate) const LOW_LATENCY_MARGIN: Duration = Duration::from_micros(250);
  /// What the lead keeps of itself a frame, so a slow frame's lead lasts a second or two at the rates a limit offers.
  pub(crate) const LEAD_KEPT: f32 = 0.995;
  /// What is left of a wait that is spun out rather than slept, a sleep waking up to this late.
  pub(crate) const SPUN: Duration = Duration::from_micros(1500);

  /// Paces the frames from the next one on as `pacing` says.
  pub(crate) fn set_pacing(&mut self, pacing: FramePacing) {
    self.pacing = pacing;
  }

  /// When the thread wakes for the next frame, a lead ahead of its due; a low-latency frame's early enough for
  /// `wait_for_start` to wait out the rest exactly. None without a limit or before the first frame.
  pub(crate) fn get_start(&self, interval: Option<Duration>) -> Option<Instant> {
    let start: Instant = self.get_due_start(interval)?;
    let early: Duration = match self.pacing {
      FramePacing::Present => Duration::ZERO,
      FramePacing::LowLatency => Self::SPUN + Self::MARGIN,
    };

    Some(start.checked_sub(early).unwrap_or(start))
  }

  /// When the frame drawn now is due, none without a limit.
  #[cfg(test)]
  pub(crate) fn get_due(&self) -> Option<Instant> {
    self.due
  }

  #[cfg(test)]
  pub(crate) fn get_lead(&self) -> Duration {
    self.lead
  }

  /// Waits, paced for low latency under a limit's `interval`, until the next frame is due to start, its lead ahead of
  /// its present's due; at once otherwise.
  pub(crate) fn wait_for_start(&self, interval: Option<Duration>) {
    if self.pacing != FramePacing::LowLatency {
      return;
    }

    if let Some(start) = self.get_due_start(interval) {
      Self::wait_until(start);
    }
  }

  /// Begins a frame at `now` under a limit's `interval`: due a step after the last, kept in step so a frame started a
  /// little late does not push every later one, and never before now, so one started past its due presents at once.
  pub(crate) fn begin(&mut self, now: Instant, interval: Option<Duration>) {
    self.begun = Some(now);
    self.due = interval.map(|interval| self.due.map_or(now, |due| due + interval).max(now));
  }

  /// Notes that the frame drawn now is ready to present, which later frames start as far ahead of their due as it took
  /// from its beginning and the pacing's margin, or what a slower recent frame took.
  pub(crate) fn note_ready(&mut self) {
    let took: Duration = self.begun.map_or(Duration::ZERO, |begun| begun.elapsed());
    let margin: Duration = match self.pacing {
      FramePacing::Present => Self::MARGIN,
      FramePacing::LowLatency => Self::LOW_LATENCY_MARGIN,
    };

    self.lead = (took + margin).max(self.lead.mul_f32(Self::LEAD_KEPT));
  }

  /// Waits until the frame drawn now is due to present.
  pub(crate) fn wait_for_present(&self) {
    if let Some(due) = self.due {
      Self::wait_until(due);
    }
  }

  /// When the next frame is due to start, a lead ahead of its present's due: none without a limit or before the first.
  fn get_due_start(&self, interval: Option<Duration>) -> Option<Instant> {
    let due: Instant = self.due? + interval?;

    Some(due.checked_sub(self.lead).unwrap_or(due))
  }

  /// Waits until `due`: slept, then spun for the last `SPUN`, as a sleep wakes late, yielding while it spins so another
  /// thread ready to run is not starved.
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
