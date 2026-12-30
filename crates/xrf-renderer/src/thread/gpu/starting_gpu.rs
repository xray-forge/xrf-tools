use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Instant;

use wgpu::util::StagingBelt;
use xrf_cache::DerivedDataCache;
use xrf_error::{XrfError, XrfResult};
use xrf_job::ThreadHeartbeat;
use xrf_renderer_core::{FrameEncoder, GraphRuntime, PipelineCache};
use xrf_streaming::LoadWorkers;

use crate::context::gpu_context::GpuContext;
use crate::frame::timing::pacing::just_in_time_pacer::JustInTimePacer;
use crate::frame::timing::pacing::present_timer::PresentTimer;
use crate::frame::timing::pacing::reflex_pacer::ReflexPacer;
use crate::frame::timing::span::frame_span_timer::FrameSpanTimer;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::shader::shader_library::ShaderLibrary;
use crate::thread::gpu::gpu_build_inputs::GpuBuildInputs;
use crate::thread::gpu::gpu_state::GpuState;
use crate::thread::gpu::persistent_pipeline_cache::PersistentPipelineCache;
use crate::thread::gpu::running_gpu::RunningGpu;
use crate::thread::gpu::unpresented_latency::UnpresentedLatency;
use crate::thread::gpu::window_surfaces::WindowSurfaces;

/// GPU while its passes build on another thread, which takes about three seconds.
///
/// It can already draw window UI overlays, such as a native host's loading view; everything else waits. Its surfaces,
/// pipelines and frame state carry over into the running GPU.
pub(crate) struct StartingGpu {
  /// Second handle on the device the passes build on.
  pub context: GpuContext,
  /// Pipeline cache shared with the pass build, holding the UI overlay pipelines.
  pub pipelines: Arc<PipelineCache>,
  /// Swapchains of windows a UI overlay was drawn into, and the UI overlay pass.
  pub surfaces: WindowSurfaces,
  /// Frame graph state kept between frames, including the timer that viewport reports read.
  pub runtime: GraphRuntime,
  /// Staging belt for UI overlay writes, kept between frames; `None` while an encoder holds it.
  pub belt: Option<StagingBelt>,
  /// Thread building the passes, until taken.
  build: JoinHandle<XrfResult<GpuState>>,
}

impl StartingGpu {
  /// Starts building the passes on `context`'s device on a new thread, with that thread's own copies of `inputs`,
  /// creating pipelines through `persistent_pipelines`.
  ///
  /// # Errors
  ///
  /// Returns an error when the thread fails to start.
  pub(crate) fn begin(
    context: GpuContext,
    persistent_pipelines: PersistentPipelineCache,
    inputs: GpuBuildInputs<'_>,
  ) -> XrfResult<Self> {
    let GpuBuildInputs {
      shaders,
      workers,
      derived_data,
    } = inputs;
    let pipelines: Arc<PipelineCache> = Arc::clone(&persistent_pipelines.cache);
    let surfaces: WindowSurfaces = WindowSurfaces::new(PipelineSource {
      cache: &pipelines,
      device: &context.device,
      shaders,
    });
    let runtime: GraphRuntime = GraphRuntime::new(&context.device, &context.queue);
    let build_context: GpuContext = context.clone();
    let shaders: ShaderLibrary = shaders.clone();
    let workers: LoadWorkers = workers.clone();
    let derived_data: Option<Arc<dyn DerivedDataCache>> = derived_data.cloned();
    let build: JoinHandle<XrfResult<GpuState>> = std::thread::Builder::new()
      .name("xrf-render-passes".into())
      .spawn(move || {
        let started: Instant = Instant::now();
        let state: XrfResult<GpuState> = GpuState::new(
          build_context,
          persistent_pipelines,
          GpuBuildInputs {
            shaders: &shaders,
            workers: &workers,
            derived_data: derived_data.as_ref(),
          },
        );

        log::info!("Renderer's passes built in {} ms", started.elapsed().as_millis());

        state
      })
      .map_err(|error| XrfError::internal(format!("The renderer's passes cannot be built: {error}")))?;

    Ok(Self {
      context,
      pipelines,
      surfaces,
      runtime,
      belt: None,
      build,
    })
  }

  /// Returns whether the build has ended, successfully or not, so `finish` does not wait.
  pub(crate) fn is_built(&self) -> bool {
    self.build.is_finished()
  }

  /// Opens a frame encoder over the kept belt or a new one.
  pub(crate) fn begin_encoder(&mut self) -> FrameEncoder {
    let device: &wgpu::Device = &self.context.device;
    let belt: StagingBelt = self.belt.take().unwrap_or_else(|| FrameEncoder::create_belt(device));

    FrameEncoder::new(device, belt)
  }

  /// Waits for the passes if needed and returns the running GPU with the surfaces, frame state and belt carried over.
  ///
  /// On failure everything is released, swapchains before the device.
  ///
  /// # Errors
  ///
  /// Returns the error of the build, or one describing its panic.
  pub(crate) fn finish(self) -> XrfResult<RunningGpu> {
    let Self {
      surfaces,
      runtime,
      belt,
      build,
      ..
    } = self;
    let gpu: GpuState = build
      .join()
      .unwrap_or_else(|_| Err(XrfError::internal("The renderer's passes panicked while built")))?;

    Ok(RunningGpu {
      frame_span: FrameSpanTimer::new(&gpu.context.device, &gpu.context.queue),
      runtime,
      belt,
      gpu,
      surfaces,
      is_pipeline_save_started: false,
      reflex: ReflexPacer::default(),
      just_in_time: JustInTimePacer::default(),
      present_timer: PresentTimer::default(),
      unpresented: UnpresentedLatency::default(),
    })
  }

  /// Releases the swapchains, then the device once the pass thread ends, so the next backend finds the windows free and
  /// no second device.
  pub(crate) fn release(mut self) {
    self.surfaces.swapchains.clear();

    // The build compiles every shader, which takes a slow machine long and is no freeze.
    if ThreadHeartbeat::rest_during(|| self.build.join()).is_err() {
      log::error!("The renderer's passes panicked while built");
    }
  }
}
