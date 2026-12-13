use std::time::{Duration, Instant};

/// Holds drawn frames that present nothing, a hidden window's composed into its stand-in or a minimised one's captures,
/// to the latency a swapchain holds presented ones to: after each, the render thread waits until the GPU finished the
/// one before. With no image to wait for, the thread would otherwise run ahead until the GPU's queue is full, every
/// readback of a frame, a capture among them, then waiting behind all the frames queued before it.
#[derive(Default)]
pub(crate) struct UnpresentedLatency {
  /// The last such frame submitted, none once a frame presents.
  previous: Option<wgpu::SubmissionIndex>,
}

impl UnpresentedLatency {
  /// Notes `submitted`, a frame presenting nothing, and waits until the GPU finished the one noted before it; answers
  /// how long it waited.
  pub(crate) fn hold(&mut self, device: &wgpu::Device, submitted: wgpu::SubmissionIndex) -> Duration {
    let Some(previous) = self.previous.replace(submitted) else {
      return Duration::ZERO;
    };
    let waiting: Instant = Instant::now();

    {
      xrf_profiler::scope!("unpresented latency");

      // A lost device answers at once, as it waits for nothing more.
      let _ = device.poll(wgpu::PollType::Wait {
        submission_index: Some(previous),
        timeout: None,
      });
    }

    waiting.elapsed()
  }

  /// Forgets the frame noted, once a frame presents: its swapchain holds the frames from then.
  pub(crate) fn release(&mut self) {
    self.previous = None;
  }
}
