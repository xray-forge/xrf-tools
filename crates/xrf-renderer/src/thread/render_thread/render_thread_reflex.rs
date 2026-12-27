use xrf_reflex::{ReflexMarker, ReflexSleepMode};
use xrf_renderer_contract::RenderLowLatency;

use super::RenderThread;
use crate::frame::timing::pacing::frame_pacing::FramePacing;
use crate::thread::gpu::running_gpu::RunningGpu;

impl RenderThread {
  /// Starts or stops NVIDIA Reflex's frame pacing, which runs while a window is low latency (`pacing`) and the settings
  /// allow it.
  ///
  /// The frame rate limit always stays with the renderer's own pacer. Reflex never paces a GPU that is still starting.
  pub(super) fn drive_reflex(&mut self, pacing: FramePacing) {
    let Some(RunningGpu { gpu, reflex, .. }) = &mut self.running else {
      return;
    };
    let mode: Option<ReflexSleepMode> = match (pacing, self.settings.low_latency) {
      (FramePacing::Standard, _) | (_, RenderLowLatency::Off) => None,
      (FramePacing::LowLatency, low_latency) => Some(ReflexSleepMode {
        is_low_latency: true,
        is_boost: low_latency == RenderLowLatency::Boost,
      }),
    };

    reflex.drive(&gpu.context.device, mode);
  }

  /// Sleeps until the driver wants this frame to start and marks its start, while Reflex paces the frames.
  pub(super) fn sleep_reflex(&mut self) {
    if let Some(running) = &mut self.running {
      xrf_profiler::scope!("reflex sleep");

      running.reflex.sleep(self.latency_frame);
    }
  }

  /// Marks that this frame reached `marker`, while Reflex paces the frames.
  pub(super) fn mark_reflex(&mut self, marker: ReflexMarker) {
    if let Some(running) = &mut self.running {
      running.reflex.mark(self.latency_frame, marker);
    }
  }
}
