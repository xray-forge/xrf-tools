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
    let Some(RunningGpu {
      gpu, reflex, surfaces, ..
    }) = &mut self.running
    else {
      return;
    };
    let mode: Option<ReflexSleepMode> = match (pacing, self.settings.low_latency) {
      (FramePacing::Standard, _) | (_, RenderLowLatency::Off) => None,
      (FramePacing::LowLatency, low_latency) => Some(ReflexSleepMode {
        is_low_latency: true,
        is_boost: low_latency == RenderLowLatency::Boost,
      }),
    };

    if surfaces.take_new_low_latency_swapchain() {
      reflex.note_new_swapchain();
    }

    reflex.drive(&gpu.context.device, surfaces.get_low_latency_surface(), mode);
  }

  /// Waits until this frame should start for the GPU to take it at once: by NVIDIA Reflex, which also marks its start,
  /// or by the renderer's own just-in-time pacer where Reflex does not run and the settings ask for low latency.
  pub(super) fn wait_for_gpu(&mut self, pacing: FramePacing) {
    let is_asked: bool = pacing == FramePacing::LowLatency && self.settings.low_latency != RenderLowLatency::Off;
    let Some(running) = self.running.as_mut().filter(|_| is_asked) else {
      return;
    };

    if running.reflex.is_pacing() {
      xrf_profiler::scope!("reflex sleep");

      running
        .reflex
        .sleep(running.surfaces.get_low_latency_surface(), self.latency_frame);
    } else if !running.gpu.context.is_lost() {
      running
        .just_in_time
        .wait_for_start(&running.gpu.context.device, self.pacer.get_lead());
    }
  }

  /// Marks that this frame reached `marker`, while Reflex paces the frames.
  pub(super) fn mark_reflex(&mut self, marker: ReflexMarker) {
    if let Some(running) = &mut self.running {
      running.mark_reflex(self.latency_frame, marker);
    }
  }
}
