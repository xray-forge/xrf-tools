use std::time::{Duration, Instant};

use crate::frame::timing::pacing::spin_sleep::SpinSleep;
use crate::frame::timing::pacing::submitted_frame_time::SubmittedFrameTime;

/// Starts each frame just in time for the GPU, so that none waits in its queue with cameras already read.
///
/// The GPU works on one frame while the next is recorded. When the frame before the last is done, the last one starts
/// on the GPU, and the next should be submitted as it ends: a GPU time later. The next frame therefore starts earlier
/// than that by the time its own work takes. A GPU that is ahead of the processor is never waited for.
#[derive(Debug, Default)]
pub(crate) struct JustInTimePacer {
  /// The frame before the last and the last one that were submitted for a present.
  submitted: [Option<SubmittedFrameTime>; 2],
  /// Latest GPU times, of which the shortest is expected of the next frame, so a varying frame starts early rather
  /// than late.
  gpu: [Option<Duration>; Self::KEPT],
  /// Number of GPU times recorded.
  recorded: usize,
}

impl JustInTimePacer {
  /// Number of the latest GPU times kept.
  const KEPT: usize = 8;
  /// Longest a wait for a frame that had already ended takes.
  const POLL_COST: Duration = Duration::from_micros(150);

  /// Records the GPU time of a finished frame.
  pub(crate) fn note_gpu_time(&mut self, time: Duration) {
    self.gpu[self.recorded % Self::KEPT] = Some(time);
    self.recorded += 1;
  }

  /// Records the submission of a frame that will be presented.
  pub(crate) fn note_submitted(&mut self, submitted: SubmittedFrameTime) {
    let [_, last] = &mut self.submitted;
    let before: Option<SubmittedFrameTime> = last.replace(submitted);

    self.submitted[0] = before;
  }

  /// Forgets the submitted frames, after which the next two start at once.
  pub(crate) fn release(&mut self) {
    self.submitted = [None, None];
  }

  /// Waits until the next frame should start, so that its work, `lead` until it is ready and then its submission, ends
  /// with the last frame's on the GPU.
  pub(crate) fn wait_for_start(&mut self, device: &wgpu::Device, lead: Duration) {
    let [Some(before), Some(last)] = &self.submitted else {
      return;
    };
    let Some(gpu) = self.gpu.iter().flatten().min() else {
      return;
    };

    xrf_profiler::scope!("just in time start");

    // Finished frames' resources are freed first, so that only a wait for the GPU takes long below.
    if device.poll(wgpu::PollType::Poll).is_err() {
      return;
    }

    let waiting: Instant = Instant::now();
    let waited: Result<wgpu::PollStatus, wgpu::PollError> = device.poll(wgpu::PollType::Wait {
      submission_index: Some(before.index.clone()),
      timeout: None,
    });

    if waited.is_err() {
      return;
    }

    let ended: Option<Instant> = (waiting.elapsed() > Self::POLL_COST).then(Instant::now);
    let submit: Duration = before.took.max(last.took);

    SpinSleep::until(Self::get_start(last.at, ended, *gpu, lead + submit));
  }

  /// Returns when to start the next frame, `work` ahead of the last one's end on the GPU.
  ///
  /// The last frame was submitted at `submitted` and takes `gpu`. It started on the GPU when the frame before it
  /// `ended`, or already at its submission when that one had ended by then (`None`).
  pub(crate) fn get_start(submitted: Instant, ended: Option<Instant>, gpu: Duration, work: Duration) -> Instant {
    ended.unwrap_or(submitted) + gpu.saturating_sub(work)
  }
}
