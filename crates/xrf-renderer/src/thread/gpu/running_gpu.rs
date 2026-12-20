use wgpu::util::StagingBelt;
use xrf_cache::DerivedDataCache;
use xrf_renderer_core::GraphRuntime;

use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::timing::pacing::reflex_pacer::ReflexPacer;
use crate::frame::timing::span::frame_span_timer::FrameSpanTimer;
use crate::thread::gpu::gpu_state::GpuState;
use crate::thread::gpu::unpresented_latency::UnpresentedLatency;
use crate::thread::gpu::window_surfaces::WindowSurfaces;

/// Running GPU after its passes are built (`StartingGpu::finish`): everything created on it plus frame state, released
/// together.
pub(crate) struct RunningGpu {
  /// NVIDIA Reflex on this GPU, started the first time a low-latency window asks for it; first, so NVAPI lets the
  /// device go before the device itself goes.
  pub reflex: ReflexPacer,
  /// Frame graph state kept between frames, including the GPU timer.
  pub runtime: GraphRuntime,
  /// GPU time per frame, which sets the time-sliced work budget.
  pub frame_span: FrameSpanTimer,
  /// Staging belt for frame writes, kept between frames; `None` while an encoder holds it.
  pub belt: Option<StagingBelt>,
  pub gpu: GpuState,
  /// Window swapchains and the UI overlay pass, carried over from the start.
  pub surfaces: WindowSurfaces,
  /// Whether driver pipelines were saved once a level first became ready.
  pub is_level_cache_saved: bool,
  /// What holds drawn frames presenting nothing to a swapchain's latency.
  pub unpresented: UnpresentedLatency,
}

impl RunningGpu {
  /// Opens a frame encoder over the kept belt or a new one.
  pub(crate) fn begin_encoder(&mut self) -> FrameEncoder {
    let device: &wgpu::Device = &self.gpu.context.device;
    let belt: StagingBelt = self.belt.take().unwrap_or_else(|| FrameEncoder::create_belt(device));

    FrameEncoder::new(device, belt)
  }

  /// Releases the GPU: waits for device work and saves driver pipelines unless lost, and releases swapchains before the
  /// device so the next backend finds windows free.
  pub(crate) fn release(mut self, derived_data: Option<&dyn DerivedDataCache>) {
    if !self.gpu.context.is_lost() {
      let _ = self.gpu.context.device.poll(wgpu::PollType::wait_indefinitely());
      self.gpu.save_driver_cache(derived_data);
    }

    self.surfaces.swapchains.clear();
  }
}
