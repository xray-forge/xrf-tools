use std::path::PathBuf;
use std::sync::PoisonError;
use std::time::Instant;

use xrf_collections::HashSet;
use xrf_dlss::Dlss;
use xrf_error::{XrfError, XrfResult};
use xrf_renderer_contract::RenderBackend;

use super::RenderThread;
use crate::context::gpu_context::GpuContext;
use crate::context::gpu_libraries::GpuLibraries;
use crate::context::library_versions::locate_dlss_runtime;
use crate::thread::gpu::gpu_build_inputs::GpuBuildInputs;
use crate::thread::gpu::persistent_pipeline_cache::PersistentPipelineCache;
use crate::thread::gpu::running_gpu::RunningGpu;
use crate::thread::gpu::starting_gpu::StartingGpu;
use crate::thread::retry_backoff::RetryBackoff;
use crate::viewport::render_viewport::RenderViewport;

impl RenderThread {
  /// Detaches viewports whose page stopped listening.
  pub(super) fn forget_gone(&mut self) {
    let before: usize = self.viewports.len();

    self.viewports.retain(|_, viewport| !viewport.get_page().is_gone());

    if self.viewports.len() != before {
      self.forget_unused_windows();
    }
  }

  /// Drops windows that no viewport is drawn into, and starts the idle clock when nothing keeps the thread.
  pub(super) fn forget_unused_windows(&mut self) {
    let used: Vec<u64> = self.viewports.values().map(RenderViewport::get_window).collect();

    self.hosts.retain(|key, _| used.contains(key));
    self.last_present.retain(|key, _| used.contains(key));
    self.window_failures.retain(|key, _| used.contains(key));

    if let Some(RunningGpu { surfaces, .. }) = &mut self.running {
      surfaces.swapchains.retain(|key, _| used.contains(key));
    }

    if let Some(StartingGpu { surfaces, .. }) = &mut self.starting {
      surfaces.swapchains.retain(|key, _| used.contains(key));
    }

    self.start_idle_clock();
  }

  /// Starts the idle clock, if it is not running, once no viewport or retain is left.
  pub(super) fn start_idle_clock(&mut self) {
    if self.viewports.is_empty() && self.retains.is_empty() && self.idle_since.is_none() {
      self.idle_since = Some(Instant::now());
    }
  }

  /// Reduces a retained thread without viewports to the GPU and its passes: drops unshown scenes and frame caches.
  ///
  /// Textures stay within the texture pool. The device is polled because wgpu frees dropped resources only then.
  pub(super) fn keep_retained(&mut self, now: Instant) {
    self.retain_scenes(&HashSet::new());
    self.sweep_pools(now);

    if let Some(RunningGpu { gpu, runtime, .. }) = &mut self.running {
      runtime.forget_frames();

      // A lost device has nothing left to finish.
      if !gpu.context.is_lost() {
        let _ = gpu.context.device.poll(wgpu::PollType::Poll);
      }
    }
  }

  /// Stops the thread unless a command arrived, and returns whether it stopped.
  ///
  /// The check runs under the link's lock, under which every command is sent. The GPU is released after the lock, so no
  /// sender waits for its teardown.
  pub(super) fn try_stop(&mut self) -> bool {
    // Without a queue no command can arrive.
    let Some(link) = self.link.upgrade() else {
      self.let_gpu_go();

      return true;
    };
    let mut link = link.lock().unwrap_or_else(|poisoned| poisoned.into_inner());

    if let Ok(command) = self.receiver.try_recv() {
      drop(link);
      self.handle(command);

      return false;
    }

    link.sender = None;
    drop(link);
    self.let_gpu_go();

    true
  }

  /// Releases the running or starting GPU with everything on its device; a starting one waits for its pass thread. A
  /// lost one is told of first.
  fn let_gpu_go(&mut self) {
    if let Some(context) = self.get_context() {
      self.device.tell_loss(context, self.memory);
      self.device.watch_lost_device(context);
    }

    if let Some(running) = self.running.take() {
      running.release();
    }

    if let Some(starting) = self.starting.take() {
      starting.release();
    }

    self.publish_device();
  }

  /// Records the device in use, running or starting, or none.
  ///
  /// DLSS is reported as absent until its background start ends, and the device is then recorded again.
  pub(super) fn publish_device(&self) {
    self.device.publish(self.get_context().map(|context| {
      let dlss: Option<&Dlss> = if context.dlss.is_started() {
        context.dlss.get()
      } else {
        None
      };

      (context, dlss)
    }));
  }

  /// Returns the device in use, running or starting, or `None` before a start.
  pub(super) fn get_context(&self) -> Option<&GpuContext> {
    match (&self.running, &self.starting) {
      (Some(running), _) => Some(&running.gpu.context),
      (None, Some(starting)) => Some(&starting.context),
      (None, None) => None,
    }
  }

  /// Releases the GPU and everything on its device, so that `ensure_gpu` starts it again.
  pub(super) fn release_gpu(&mut self) {
    self.let_gpu_go();

    // The peak belongs to the released GPU's allocator, so the next GPU starts its own.
    self.peak_allocated = None;
    self.memory = None;

    // The scenes went with the GPU. The world streams them again from the start, and the viewports wait until they are
    // complete.
    self.scenes.clear();
    self
      .reopening
      .hold(self.viewports.values().filter_map(RenderViewport::get_shown_scene));
    self
      .world
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .restart_scenes();

    // Captures are released before the views, which would report the viewport as showing another scene.
    for viewport in self.viewports.values_mut() {
      viewport.forget_binding();
      viewport.get_ui_overlay_mut().release_gpu();
      viewport.release_captures();
      viewport.release_views();
    }
  }

  /// Starts the GPU when it is missing or lost, then records the device in use.
  pub(super) fn ensure_gpu(&mut self) {
    self.start_gpu();
    self.publish_device();
  }

  /// Starts the GPU when it is missing or lost, on the requested backend or the first that works.
  ///
  /// The device is created at once, and the passes are built on their own thread.
  fn start_gpu(&mut self) {
    if let Some(reason) = self.get_context().and_then(GpuContext::describe_loss) {
      self.release_gpu();
      self.hold_restart(reason);
    }

    if self.starting.as_ref().is_some_and(StartingGpu::is_built) {
      self.finish_start();
    }

    if self.running.is_some() || self.starting.is_some() {
      return;
    }

    let asked: Option<RenderBackend> = RenderBackend::get_asked(self.settings.backend);
    let is_d3d12: bool = RenderBackend::get_preferred(asked) == RenderBackend::D3d12;

    if is_d3d12 && !self.device.try_forget_lost_device(Instant::now()) {
      return;
    }

    if self.failure.as_ref().is_some_and(|failure| !failure.is_due()) {
      return;
    }

    let dxc: Option<PathBuf> = self.libraries.locate_library(GpuContext::DXC_LIBRARY);
    let dlss: Option<PathBuf> =
      locate_dlss_runtime(self.libraries.as_ref()).and_then(|library| library.parent().map(PathBuf::from));
    let started: XrfResult<StartingGpu> = GpuContext::create_preferred(
      asked,
      self.settings.gpu,
      GpuLibraries {
        dxc: dxc.as_deref(),
        dlss: dlss.as_deref(),
      },
    )
    .and_then(|context| {
      let inputs: GpuBuildInputs<'_> = GpuBuildInputs {
        shaders: &self.shaders,
        workers: &self.workers,
        derived_data: self.derived_data.as_ref(),
      };
      let persistent_pipelines: PersistentPipelineCache = PersistentPipelineCache::open(&context, inputs.derived_data);

      StartingGpu::begin(context, persistent_pipelines, inputs)
    });

    match started {
      Ok(starting) => self.starting = Some(starting),
      Err(error) => self.fail_start(&error),
    }
  }

  /// Holds back the restart after a loss for `reason` that soon follows another, as a standing failure.
  fn hold_restart(&mut self, reason: String) {
    let Some(pause) = self.loss_backoff.lose(Instant::now()) else {
      log::warn!("Restarting the renderer after its GPU was lost");

      return;
    };

    log::warn!("Restarting the renderer in {pause:?}, as its GPU was lost again");

    for viewport in self.viewports.values_mut() {
      viewport.get_page_mut().tell_failure(&reason);
    }

    self.failure = Some(RetryBackoff::waiting(reason, pause));
  }

  /// Takes the built passes and runs the GPU; on failure it releases the start and its UI overlay textures and retries
  /// after a backoff.
  fn finish_start(&mut self) {
    let Some(starting) = self.starting.take() else {
      return;
    };

    match starting.finish() {
      Ok(running) => {
        self.running = Some(running);
        self.apply_texture_quality();
        self.failure = None;
        self.device.tell_start(Ok(()));
        self.tell_recovery();
      }
      Err(error) => {
        for viewport in self.viewports.values_mut() {
          viewport.get_ui_overlay_mut().release_gpu();
        }

        self.fail_start(&error);
      }
    }
  }

  /// Returns the failure that keeps window `window` undrawn, the GPU's or else its swapchain's, while it waits for a
  /// retry.
  ///
  /// Returns `None` while a GPU is starting, since its result is unknown.
  pub(super) fn get_standing_failure(&self, window: u64) -> Option<&RetryBackoff> {
    match (&self.starting, &self.failure) {
      (Some(_), _) => None,
      (None, Some(failure)) => Some(failure),
      (None, None) => self.window_failures.get(&window),
    }
  }

  /// Tells viewports they can be drawn again, once neither the GPU nor their window has a standing failure.
  pub(crate) fn tell_recovery(&mut self) {
    if self.failure.is_some() {
      return;
    }

    for viewport in self.viewports.values_mut() {
      if !self.window_failures.contains_key(&viewport.get_window()) {
        viewport.get_page_mut().recover();
      }
    }
  }

  /// Records a failed GPU start, logged once per reason and reported to every viewport, and schedules a retry.
  pub(crate) fn fail_start(&mut self, error: &XrfError) {
    let message: String = error.to_string();
    let is_new: bool = match &mut self.failure {
      Some(failure) => failure.fail(message.clone()),
      None => {
        self.failure = Some(RetryBackoff::new(message.clone()));

        true
      }
    };

    if is_new {
      log::error!("Renderer cannot start: {message}");
      self.device.tell_start(Err(&message));
    }

    for viewport in self.viewports.values_mut() {
      viewport.get_page_mut().tell_failure(&message);
    }
  }
}
