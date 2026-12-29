use std::time::{Duration, Instant};

use crate::frame::timing::pacing::frame_pacing::FramePacing;
use crate::frame::timing::pacing::recent_times::RecentTimes;
use crate::frame::timing::pacing::spin_sleep::SpinSleep;

/// Schedules the start, submission and showing of frames under a frame rate limit.
///
/// Frames are submitted at due times one interval apart, and shown a fixed time after, so uneven work moves neither. A
/// frame starts ahead of its due time by a lead: the recent slowest time from start to ready plus the pacing's margin.
/// It is shown after the recent slowest GPU time plus a margin.
#[derive(Debug, Default)]
pub(crate) struct FramePacer {
  /// Due submission time of the current frame; `None` without a limit.
  due: Option<Instant>,
  /// Start time of the current frame, moved past the part of its image wait that is not counted.
  begun: Option<Instant>,
  /// Time a frame starts ahead of its due submission.
  lead: Duration,
  /// Recent GPU times.
  gpu: RecentTimes,
  /// Time from the current frame's due submission until it is shown; `None` to show it once done.
  hold: Option<Duration>,
  pacing: FramePacing,
}

impl FramePacer {
  /// Margin added to the lead under `FramePacing::Standard`, which also covers a late wake.
  pub(crate) const MARGIN: Duration = Duration::from_millis(1);
  /// Margin added to the lead under `FramePacing::LowLatency`, whose start is spun out exactly, so it covers only the
  /// spread of the work and the submission's own wake.
  pub(crate) const LOW_LATENCY_MARGIN: Duration = Duration::from_micros(250);
  /// Factor the lead decays by each frame, so a slow frame affects it for a second or two.
  pub(crate) const LEAD_KEPT: f32 = 0.995;
  /// Margin added to the GPU time before a frame is shown, which covers the GPU's start and the present.
  pub(crate) const GPU_MARGIN: Duration = Duration::from_micros(400);
  /// Most the hold changes from one frame to the next, since a jump would itself show as an uneven frame.
  pub(crate) const HOLD_STEP: Duration = Duration::from_micros(50);
  /// Most of a frame's wait for its window's image that counts as its work.
  ///
  /// Taking an image has a cost of its own. A longer wait is for an earlier frame to be shown, and a longer lead would
  /// only lengthen it.
  pub(crate) const IMAGE_WAIT_COUNTED: Duration = Duration::from_millis(1);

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
      FramePacing::Standard => Duration::ZERO,
      FramePacing::LowLatency => SpinSleep::SPUN + Self::MARGIN,
    };

    Some(start.checked_sub(early).unwrap_or(start))
  }

  /// Returns the due submission time of the current frame, or `None` without a limit.
  #[cfg(test)]
  pub(crate) fn get_due(&self) -> Option<Instant> {
    self.due
  }

  /// Returns the time a frame needs from its start until it is ready to submit.
  pub(crate) fn get_lead(&self) -> Duration {
    self.lead
  }

  /// Returns when the current frame should be shown, or `None` when it should be shown once done: without a limit,
  /// before the GPU's time is known, and unless the pacing is low latency.
  pub(crate) fn get_shown_at(&self) -> Option<Instant> {
    Some(self.due? + self.hold?)
  }

  /// Waits until the next frame should start under low-latency pacing with a limit; returns at once otherwise.
  pub(crate) fn wait_for_start(&self, interval: Option<Duration>) {
    if self.pacing != FramePacing::LowLatency {
      return;
    }

    if let Some(start) = self.get_due_start(interval) {
      SpinSleep::until(start);
    }
  }

  /// Begins a frame at `now`, due one interval after the last frame's due time and never before `now`.
  ///
  /// Counting from the last due time keeps a late start from delaying every later frame.
  pub(crate) fn begin(&mut self, now: Instant, interval: Option<Duration>) {
    self.begun = Some(now);
    self.hold = self.get_next_hold(interval);
    // A frame cannot start before the last one is submitted, so a longer lead would only keep a hitch's effect alive.
    self.lead = interval.map_or(self.lead, |interval| self.lead.min(interval));
    self.due = interval.map(|interval| self.due.map_or(now, |due| due + interval).max(now));
  }

  /// Records the time the current frame waited for its window's image after it began.
  pub(crate) fn note_image_wait(&mut self, wait: Duration) {
    self.begun = self
      .begun
      .map(|begun| begun + wait.saturating_sub(Self::IMAGE_WAIT_COUNTED));
  }

  /// Records the GPU time of a finished frame.
  pub(crate) fn note_gpu_time(&mut self, time: Duration) {
    self.gpu.push(time);
  }

  /// Records that the current frame is ready to submit and updates the lead from the time it took.
  pub(crate) fn note_ready(&mut self) {
    let took: Duration = self.begun.map_or(Duration::ZERO, |begun| begun.elapsed());
    let margin: Duration = match self.pacing {
      FramePacing::Standard => Self::MARGIN,
      FramePacing::LowLatency => Self::LOW_LATENCY_MARGIN,
    };

    self.lead = (took + margin).max(self.lead.mul_f32(Self::LEAD_KEPT));
  }

  /// Waits until the current frame's due submission time and returns the time waited.
  pub(crate) fn wait_for_submit(&self) -> Duration {
    let waiting: Instant = Instant::now();

    if let Some(due) = self.due {
      xrf_profiler::scope!("frame rate limit");

      SpinSleep::until(due);
    }

    waiting.elapsed()
  }

  /// Returns the hold of the next frame, at most a step from the last one towards the recent slowest GPU time.
  ///
  /// It is never more than `interval`, also right after the limit rises, so a GPU slower than the limit is not held
  /// back.
  fn get_next_hold(&self, interval: Option<Duration>) -> Option<Duration> {
    if self.pacing != FramePacing::LowLatency {
      return None;
    }

    let interval: Duration = interval?;
    let wanted: Duration = self.gpu.get_slowest()? + Self::GPU_MARGIN;
    let stepped: Duration = self.hold.map_or(wanted, |hold| {
      wanted.clamp(hold.saturating_sub(Self::HOLD_STEP), hold + Self::HOLD_STEP)
    });

    Some(stepped.min(interval))
  }

  /// Returns when the next frame should start, or `None` without a limit or before the first frame.
  fn get_due_start(&self, interval: Option<Duration>) -> Option<Instant> {
    let due: Instant = self.due? + interval?;

    Some(due.checked_sub(self.lead).unwrap_or(due))
  }
}
