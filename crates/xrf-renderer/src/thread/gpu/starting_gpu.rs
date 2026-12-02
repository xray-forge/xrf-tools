use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Instant;

use wgpu::util::StagingBelt;
use xrf_error::{XrfError, XrfResult};
use xrf_renderer_core::{GraphRuntime, PipelineCache};

use crate::context::gpu_context::GpuContext;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::timing::frame_span_timer::FrameSpanTimer;
use crate::host::render_cache_store::RenderCacheStore;
use crate::host::render_resources::RenderResources;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::shader::shader_library::ShaderLibrary;
use crate::thread::gpu::gpu_sources::GpuSources;
use crate::thread::gpu::gpu_state::GpuState;
use crate::thread::gpu::kept_pipelines::KeptPipelines;
use crate::thread::gpu::running_gpu::RunningGpu;
use crate::thread::gpu::window_surfaces::WindowSurfaces;
use crate::thread::queue::render_workers::RenderWorkers;

/// GPU while its passes build on another thread, about three seconds. It can already draw window UI overlays (a native
/// host's interface, such as a loading view); everything else waits. Its surfaces, pipelines and frame state carry over
/// into the running GPU.
pub(crate) struct StartingGpu {
  /// Second handle on the device the passes build on.
  pub context: GpuContext,
  /// Pipeline cache shared with the pass build, holding the UI overlay pipelines.
  pub pipelines: Arc<PipelineCache>,
  /// Swapchains of windows a UI overlay was drawn into, and the UI overlay pass.
  pub surfaces: WindowSurfaces,
  /// Frame state kept between frames, including the timer viewport reports read.
  pub runtime: GraphRuntime,
  /// Staging belt for UI overlay writes, kept between frames; `None` while an encoder holds it.
  pub belt: Option<StagingBelt>,
  /// Thread building the passes, until taken.
  build: JoinHandle<XrfResult<GpuState>>,
}

impl StartingGpu {
  /// Starts building passes on `context`'s device on their own thread, from that thread's copies of the sources.
  ///
  /// # Errors
  ///
  /// Returns an error when the thread fails to start.
  pub(crate) fn begin(
    context: GpuContext,
    shaders: &ShaderLibrary,
    workers: &RenderWorkers,
    resources: &Arc<dyn RenderResources>,
    store: Option<&Arc<dyn RenderCacheStore>>,
  ) -> XrfResult<Self> {
    let kept: KeptPipelines = KeptPipelines::open(&context, store.map(Arc::as_ref));
    let pipelines: Arc<PipelineCache> = Arc::clone(&kept.cache);
    let surfaces: WindowSurfaces = WindowSurfaces::new(PipelineSource {
      cache: &pipelines,
      device: &context.device,
      shaders,
    });
    let runtime: GraphRuntime = GraphRuntime::new(&context.device, &context.queue);
    let built: GpuContext = context.clone();
    let shaders: ShaderLibrary = shaders.clone();
    let workers: RenderWorkers = workers.clone();
    let resources: Arc<dyn RenderResources> = Arc::clone(resources);
    let store: Option<Arc<dyn RenderCacheStore>> = store.cloned();
    let build: JoinHandle<XrfResult<GpuState>> = std::thread::Builder::new()
      .name("xrf-render-passes".into())
      .spawn(move || {
        let building: Instant = Instant::now();
        let state: XrfResult<GpuState> = GpuState::new(
          built,
          kept,
          GpuSources {
            shaders: &shaders,
            workers: &workers,
            resources: resources.as_ref(),
            store: store.as_deref(),
          },
        );

        log::info!("Renderer's passes built in {} ms", building.elapsed().as_millis());

        state
      })
      .map_err(|error| XrfError::new_unexpected_error(format!("The renderer's passes cannot be built: {error}")))?;

    Ok(Self {
      context,
      pipelines,
      surfaces,
      runtime,
      belt: None,
      build,
    })
  }

  /// Returns whether the pass build finished or failed, so `finish` does not wait.
  pub(crate) fn is_built(&self) -> bool {
    self.build.is_finished()
  }

  /// Opens a frame encoder over the kept belt or a new one.
  pub(crate) fn begin_encoder(&mut self) -> FrameEncoder {
    let device: &wgpu::Device = &self.context.device;
    let belt: StagingBelt = self.belt.take().unwrap_or_else(|| FrameEncoder::create_belt(device));

    FrameEncoder::new(device, belt)
  }

  /// Returns the running GPU once passes are built, waiting if needed and carrying over surfaces, frame state and belt.
  /// On failure everything is released, swapchains before the device.
  ///
  /// # Errors
  ///
  /// Returns the build error, or a panic error.
  pub(crate) fn finish(self) -> XrfResult<RunningGpu> {
    let Self {
      surfaces,
      runtime,
      belt,
      build,
      ..
    } = self;
    let gpu: GpuState = build.join().unwrap_or_else(|_| {
      Err(XrfError::new_unexpected_error(
        "The renderer's passes panicked while built",
      ))
    })?;

    Ok(RunningGpu {
      frame_span: FrameSpanTimer::new(&gpu.context.device, &gpu.context.queue),
      runtime,
      belt,
      gpu,
      surfaces,
      is_level_cache_saved: false,
    })
  }

  /// Releases the GPU: swapchains first, then the device once the pass thread ends, so the next backend finds windows
  /// free and no second device.
  pub(crate) fn release(mut self) {
    self.surfaces.swapchains.clear();

    if self.build.join().is_err() {
      log::error!("The renderer's passes panicked while built");
    }
  }
}
