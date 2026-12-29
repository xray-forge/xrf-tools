use wgpu::util::StagingBelt;
use xrf_reflex::ReflexMarker;
use xrf_renderer_core::{FrameEncoder, GraphRuntime};

use crate::frame::timing::pacing::just_in_time_pacer::JustInTimePacer;
use crate::frame::timing::pacing::present_timer::PresentTimer;
use crate::frame::timing::pacing::reflex_pacer::ReflexPacer;
use crate::frame::timing::span::frame_span_timer::FrameSpanTimer;
use crate::thread::gpu::gpu_state::GpuState;
use crate::thread::gpu::unpresented_latency::UnpresentedLatency;
use crate::thread::gpu::window_surfaces::WindowSurfaces;

/// GPU whose passes are built (`StartingGpu::finish`), with the state its frames keep.
pub(crate) struct RunningGpu {
  /// NVIDIA Reflex on this GPU, started the first time a low-latency window asks for it. It is the first field so that
  /// NVAPI releases the device before the device is dropped.
  pub reflex: ReflexPacer,
  /// Just-in-time start of a low-latency window's frames where Reflex does not pace them.
  pub just_in_time: JustInTimePacer,
  /// Frame graph state kept between frames, including the GPU timer.
  pub runtime: GraphRuntime,
  /// GPU time per frame, from which the time slicing budget is set.
  pub frame_span: FrameSpanTimer,
  /// Staging belt for frame writes, kept between frames; `None` while an encoder holds it.
  pub belt: Option<StagingBelt>,
  /// Hold that shows a rate-limited window's frames at even times. It comes before `gpu` and `surfaces`, because the
  /// last of them to go unloads Direct3D 12, which the hold's fence still needs.
  pub present_timer: PresentTimer,
  pub gpu: GpuState,
  /// Window swapchains and the UI overlay pass, carried over from the starting GPU.
  pub surfaces: WindowSurfaces,
  /// Whether saving the pipelines was started after a level first became ready.
  pub is_level_cache_saved: bool,
  /// Latency limit for drawn frames that present nothing.
  pub unpresented: UnpresentedLatency,
}

impl RunningGpu {
  /// Opens a frame encoder over the kept belt or a new one.
  pub(crate) fn begin_encoder(&mut self) -> FrameEncoder {
    let device: &wgpu::Device = &self.gpu.context.device;
    let belt: StagingBelt = self.belt.take().unwrap_or_else(|| FrameEncoder::create_belt(device));

    FrameEncoder::new(device, belt)
  }

  /// Marks that frame `frame` reached `marker`, while Reflex paces the frames.
  pub(crate) fn mark_reflex(&mut self, frame: u64, marker: ReflexMarker) {
    self.reflex.mark(self.surfaces.get_low_latency_surface(), frame, marker);
  }

  /// Releases the GPU after waiting for its work, and saves the pipelines unless the device was lost.
  ///
  /// Swapchains are dropped before the device, so the windows are free for the next backend.
  pub(crate) fn release(mut self) {
    if !self.gpu.context.is_lost() {
      let _ = self.gpu.context.device.poll(wgpu::PollType::wait_indefinitely());
      self.gpu.kept_pipelines.save();
    }

    self.surfaces.swapchains.clear();
  }
}
