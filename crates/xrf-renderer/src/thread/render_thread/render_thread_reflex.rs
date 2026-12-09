use xrf_reflex::{ReflexMarker, ReflexSleepMode};

use super::RenderThread;
use crate::contract::settings::render_low_latency::RenderLowLatency;
use crate::frame::timing::pacing::frame_pacing::FramePacing;
use crate::thread::gpu::running_gpu::RunningGpu;

impl RenderThread {
  /// Has NVIDIA Reflex sleep each frame to its just-in-time start while a window is low latency (`pacing`) and the
  /// settings ask for it, or stop; the frame rate's limit stays the renderer's own pacer's either way. The starting
  /// GPU's frames are never Reflex's.
  pub(super) fn drive_reflex(&mut self, pacing: FramePacing) {
    let Some(RunningGpu { gpu, reflex, .. }) = &mut self.running else {
      return;
    };
    let mode: Option<ReflexSleepMode> = match (pacing, self.settings.low_latency) {
      (FramePacing::Present, _) | (_, RenderLowLatency::Off) => None,
      (FramePacing::LowLatency, low_latency) => Some(ReflexSleepMode {
        is_low_latency: true,
        is_boost: low_latency == RenderLowLatency::Boost,
      }),
    };

    reflex.drive(&gpu.context.device, mode);
  }

  /// Sleeps where NVIDIA's driver times this frame to start, and marks its start, while Reflex paces the frames.
  pub(super) fn sleep_reflex(&mut self) {
    if let Some(running) = &mut self.running {
      xrf_profiler::scope!("reflex sleep");

      running.reflex.sleep(self.latency_frame);
    }
  }

  /// Marks this frame reaching `marker` while NVIDIA Reflex paces the frames.
  pub(super) fn mark_reflex(&mut self, marker: ReflexMarker) {
    if let Some(running) = &mut self.running {
      running.reflex.mark(self.latency_frame, marker);
    }
  }
}
