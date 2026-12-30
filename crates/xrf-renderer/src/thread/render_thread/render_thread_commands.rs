use std::sync::{Arc, PoisonError};
use std::time::Instant;

use xrf_renderer_contract::{
  RenderBackend, RenderEventSink, RenderFrameReport, RenderLoadReport, RenderMemoryDetail, RenderMemoryReport,
  RenderSceneId, RenderSettings, RenderTextureReport, RenderViewportId, RenderWindowHost,
};

use super::RenderThread;
use crate::capture::capture_plan::CapturePlan;
use crate::frame::readback::gpu_memory::GpuMemory;
use crate::scene::level::level_scene::LevelScene;
use crate::thread::gpu::running_gpu::RunningGpu;
use crate::thread::queue::render_command::RenderCommand;
use crate::viewport::capture::pending_screenshot::PendingScreenshot;
use crate::viewport::pick::pending_pick::PendingPick;
use crate::viewport::render_viewport::RenderViewport;

impl RenderThread {
  pub(crate) fn handle(&mut self, command: RenderCommand) {
    match command {
      RenderCommand::Attach { id, host, sink } => self.attach(id, host, sink),
      RenderCommand::Detach { id } => {
        self.viewports.remove(&id);
        self.forget_unused_windows();
      }
      RenderCommand::Retain { id } => {
        self.retains.insert(id);
        self.idle_since = None;
        // A retain after a stop keeps the thread running, as an attach does.
        self.stopping = None;
      }
      RenderCommand::Release { id } => {
        self.retains.remove(&id);
        self.start_idle_clock();
      }
      RenderCommand::Handled { reply } => {
        let _ = reply.send(());
      }
      RenderCommand::LoseGpu => {
        if let Some(context) = self.get_context() {
          context.lose();
        }
      }
      RenderCommand::Stop { reply } => {
        self.viewports.clear();
        self.retains.clear();
        self.forget_unused_windows();
        self.stopping = Some(reply);
      }
      RenderCommand::Layout { id, layout } => self.edit_viewport(id, |viewport| viewport.lay_out(layout)),
      // Applied at the next frame that is not building passes, like a shader reloaded from disk.
      RenderCommand::ShaderOverrides { modules } => self.shader_overrides = Some(modules),
      RenderCommand::ReloadTextures { names } => {
        if let Some(RunningGpu { gpu, .. }) = &mut self.running {
          gpu.textures.reload(&names);
          gpu.weather_textures.reload(&names);
        }
      }
      RenderCommand::Settings { settings } => self.change_settings(settings),
      RenderCommand::Background { is_background } => self.is_background = is_background,
      RenderCommand::DrawHidden { is_drawn } => self.is_drawn_hidden = is_drawn,
      RenderCommand::Options { id, options } => self.edit_viewport(id, |viewport| viewport.set_options(*options)),
      RenderCommand::Overlays { id, overlays, scene } => {
        self.edit_viewport(id, |viewport| viewport.set_overlays(overlays, scene));
      }
      RenderCommand::UiOverlay { id, ui_overlay } => {
        self.edit_viewport(id, |viewport| viewport.get_ui_overlay_mut().set(ui_overlay));
      }
      RenderCommand::UiOverlayTextures { id, textures } => {
        self.edit_viewport(id, |viewport| viewport.get_ui_overlay_mut().change_textures(textures));
      }
      RenderCommand::Selection { id, selection } => self.edit_viewport(id, |viewport| viewport.select(selection)),
      RenderCommand::Pick {
        id,
        x,
        y,
        is_through,
        reply,
      } => {
        let pick: PendingPick = PendingPick {
          x,
          y,
          is_through,
          reply,
        };

        match self.viewports.get_mut(&id) {
          Some(viewport) => viewport.ask_pick(pick),
          None => pick.miss(0),
        }
      }
      RenderCommand::DescribeTextures { id, reply } => {
        let _ = reply.send(self.describe_textures(id));
      }
      RenderCommand::DescribeLoad { id, reply } => {
        let _ = reply.send(self.describe_load(id));
      }
      RenderCommand::DescribeSceneLoad { id, reply } => {
        let _ = reply.send(self.describe_scene_load(id));
      }
      RenderCommand::DescribeFrame { id, reply } => {
        let described: Option<RenderFrameReport> = self
          .viewports
          .get(&id)
          .and_then(|viewport| viewport.get_page().get_frame())
          .cloned();

        let _ = reply.send(described);
      }
      RenderCommand::DescribeMemory { detail, reply } => {
        let _ = reply.send(self.describe_memory(detail));
      }
      RenderCommand::LocateSpawnObject { id, object, reply } => {
        let sphere: Option<[f32; 4]> = self
          .get_shown_scene(id)
          .and_then(|scene| scene.get_object_sphere(object))
          .map(|sphere| sphere.to_array());

        let _ = reply.send(sphere);
      }
      RenderCommand::Capture { id, reply } => self.edit_viewport(id, |viewport| viewport.ask_capture(reply)),
      RenderCommand::Screenshot { id, screenshot, reply } => self.edit_viewport(id, |viewport| {
        viewport.ask_screenshot(PendingScreenshot { screenshot, reply });
      }),
      RenderCommand::CaptureMap { id, capture, events } => {
        let most: u32 = self.get_most_texture();

        self.begin_capture(id, events, CapturePlan::new_map(capture, most));
      }
      RenderCommand::CaptureObject { id, capture, events } => {
        let most: u32 = self.get_most_texture();

        self.begin_capture(id, events, CapturePlan::new_object(capture, most));
      }
      RenderCommand::CaptureSequence { id, sequence, events } => self.begin_sequence(id, sequence, events),
      RenderCommand::Record { id, size, events } => self.begin_record(id, size, events),
      RenderCommand::StopRecord { id } => {
        self.edit_viewport(id, |viewport| viewport.stop_record("The recording was stopped"));
      }
      RenderCommand::StepClock { step } => self.clock.set_step(step),
    }
  }

  /// Attaches a viewport to its window, reporting at once a GPU or window failure that is waiting for a retry.
  ///
  /// A viewport attached already is replaced, and the window it leaves is dropped unless another draws into it.
  fn attach(&mut self, id: RenderViewportId, host: Arc<dyn RenderWindowHost>, sink: Box<dyn RenderEventSink>) {
    let window: u64 = host.get_key();
    let mut viewport: RenderViewport = RenderViewport::new(id, window, sink, Instant::now());

    // Other viewports were told when it failed; this one would otherwise wait up to a minute for the next try.
    if let Some(failure) = self.get_standing_failure(window) {
      viewport.get_page_mut().tell_failure(failure.get_reason());
    }

    self.hosts.entry(window).or_insert(host);

    if self.viewports.insert(id, viewport).is_some() {
      self.forget_unused_windows();
    }

    self.idle_since = None;
    // An attach after a stop keeps the thread running, and the stop is not answered.
    self.stopping = None;
  }

  /// Applies `edit` to a viewport, if it still exists.
  fn edit_viewport(&mut self, id: RenderViewportId, edit: impl FnOnce(&mut RenderViewport)) {
    if let Some(viewport) = self.viewports.get_mut(&id) {
      edit(viewport);
    }
  }

  /// Applies `settings` from the next frame.
  ///
  /// A changed backend or GPU takes effect at once: a running GPU restarts unless it already matches the choice, and a
  /// failed start is retried without waiting. A change to the automatic GPU always restarts, since it may pick a
  /// different one. A choice that cannot start falls back as at any start.
  fn change_settings(&mut self, settings: RenderSettings) {
    let is_backend_changed: bool = settings.backend != self.settings.backend;
    let is_gpu_changed: bool = settings.gpu != self.settings.gpu;

    if is_backend_changed || is_gpu_changed {
      let preferred: RenderBackend = RenderBackend::get_preferred(RenderBackend::get_asked(settings.backend));
      let is_restarted: bool = self.get_context().is_some_and(|context| {
        (is_backend_changed && context.backend != preferred)
          || (is_gpu_changed && settings.gpu.is_none_or(|asked| asked != context.gpu))
      });

      if is_restarted {
        log::info!("Restarting the renderer on {}", preferred.get_label());
        self.release_gpu();
      }

      self.failure = None;
    }

    self.frame_threads.apply(settings.thread_affinity);
    self.settings = settings;
    self.apply_texture_quality();
  }

  /// Returns the textures of the scene a viewport shows, empty without a scene or a GPU.
  fn describe_textures(&self, viewport: RenderViewportId) -> Vec<RenderTextureReport> {
    self
      .running
      .as_ref()
      .zip(self.get_shown_scene(viewport))
      .map(|(running, scene)| scene.describe_textures(&running.gpu.textures))
      .unwrap_or_default()
  }

  /// Returns the load progress of the scene a viewport asks to show, or `None` before it is created.
  fn describe_load(&self, viewport: RenderViewportId) -> Option<RenderLoadReport> {
    self.describe_scene_load(self.get_asked_scene(viewport)?)
  }

  /// Returns a scene's load progress, shown or not, or `None` before it is created or while no GPU runs.
  fn describe_scene_load(&self, id: RenderSceneId) -> Option<RenderLoadReport> {
    let running: &RunningGpu = self.running.as_ref()?;

    Some(self.scenes.get(&id)?.level.describe_load(id, &running.gpu.textures))
  }

  /// Returns the memory held on the running GPU at the given `detail`, or `None` while no GPU runs.
  fn describe_memory(&mut self, detail: RenderMemoryDetail) -> Option<RenderMemoryReport> {
    let running: &RunningGpu = self.running.as_ref()?;
    let (adapter, device): (&wgpu::Adapter, &wgpu::Device) =
      (&running.gpu.context.adapter, &running.gpu.context.device);
    let memory: GpuMemory = match detail {
      RenderMemoryDetail::Totals => GpuMemory::count(adapter, device),
      RenderMemoryDetail::Sections => {
        xrf_profiler::scope!("walk memory");

        GpuMemory::walk(adapter, device)
      }
    };

    Some(Self::report_memory(
      &mut self.peak_allocated,
      &memory,
      [&self.texture_pool, &self.geometry_pool],
    ))
  }

  /// Returns the scene the world currently wants in a viewport, which may be ahead of the frame that shows it.
  ///
  /// A poll after a switch therefore never reports the previous scene as the requested one.
  pub(super) fn get_asked_scene(&self, viewport: RenderViewportId) -> Option<RenderSceneId> {
    self
      .world
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .get_asked_scene(viewport)
  }

  /// Returns the scene a viewport shows, if any.
  fn get_shown_scene(&self, viewport: RenderViewportId) -> Option<&LevelScene> {
    let id: RenderSceneId = self.viewports.get(&viewport)?.get_shown_scene()?;

    self.scenes.get(&id).map(|scene| &scene.level)
  }
}
