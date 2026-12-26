use std::time::{Duration, Instant};

/// Limits the latency of drawn frames that present nothing, such as those of hidden windows or a minimised window's
/// captures.
///
/// After each such frame the render thread waits until the GPU finished the previous one. Without a swapchain image to
/// wait for, it would fill the GPU's queue, and every readback would wait behind all queued frames.
#[derive(Default)]
pub(crate) struct UnpresentedLatency {
  /// Last such frame submitted; `None` once a frame presents.
  previous: Option<wgpu::SubmissionIndex>,
}

impl UnpresentedLatency {
  /// Records the submission of a frame that presents nothing and waits for the previous one; returns the time waited.
  pub(crate) fn hold(&mut self, device: &wgpu::Device, submitted: wgpu::SubmissionIndex) -> Duration {
    let Some(previous) = self.previous.replace(submitted) else {
      return Duration::ZERO;
    };
    let waiting: Instant = Instant::now();

    {
      xrf_profiler::scope!("unpresented latency");

      // A lost device returns at once.
      let _ = device.poll(wgpu::PollType::Wait {
        submission_index: Some(previous),
        timeout: None,
      });
    }

    waiting.elapsed()
  }

  /// Forgets the recorded frame, since a presenting frame is held back by its swapchain.
  pub(crate) fn release(&mut self) {
    self.previous = None;
  }
}
