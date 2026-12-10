use std::sync::{Arc, PoisonError};
use std::time::Instant;

use super::RenderThread;
use crate::capture::capture_plan::CapturePlan;
use crate::contract::report::frame::render_frame_report::RenderFrameReport;
use crate::contract::report::frame::render_memory_detail::RenderMemoryDetail;
use crate::contract::report::frame::render_memory_report::RenderMemoryReport;
use crate::contract::report::load::render_load_report::RenderLoadReport;
use crate::contract::report::texture::render_texture_report::RenderTextureReport;
use crate::contract::settings::gpu::render_backend::RenderBackend;
use crate::contract::settings::render_settings::RenderSettings;
use crate::contract::viewport::render_viewport_id::RenderViewportId;
use crate::frame::readback::gpu_memory::GpuMemory;
use crate::host::render_event_sink::RenderEventSink;
use crate::host::render_window_host::RenderWindowHost;
use crate::host::world::render_scene_id::RenderSceneId;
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
        // A retain after a stop keeps the thread, as an attach does.
        self.stopping = None;
      }
      RenderCommand::Release { id } => {
        self.retains.remove(&id);
        self.start_idle_clock();
      }
      RenderCommand::Handled { reply } => {
        let _ = reply.send(());
      }
      RenderCommand::Stop { reply } => {
        self.viewports.clear();
        self.retains.clear();
        self.forget_unused_windows();
        self.stopping = Some(reply);
      }
      RenderCommand::Layout { id, layout } => self.edit_viewport(id, |viewport| viewport.lay_out(layout)),
      // Taken in at the next frame that builds no passes, as a shader read from disk is.
      RenderCommand::ShaderOverrides { modules } => self.shader_overrides = Some(modules),
      RenderCommand::ReloadTextures { names } => {
        if let Some(RunningGpu { gpu, .. }) = &mut self.running {
          gpu.textures.reload(&names);
          gpu.weather_textures.reload(&names);
        }
      }
      RenderCommand::Settings { settings } => self.change_settings(settings),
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

        self.begin_capture(id, events, |_| CapturePlan::new_map(capture, most));
      }
      RenderCommand::CaptureCube { id, capture, events } => {
        let most: u32 = self.get_most_texture();

        self.begin_capture(id, events, |viewport| {
          CapturePlan::new_cube(
            capture,
            &viewport.get_world().camera,
            Self::get_far_limit(viewport),
            most,
          )
        });
      }
      RenderCommand::CaptureSequence { id, sequence, events } => self.begin_sequence(id, sequence, events),
      RenderCommand::Record { id, size, events } => self.begin_record(id, size, events),
      RenderCommand::StopRecord { id } => {
        self.edit_viewport(id, |viewport| viewport.stop_record("The recording was stopped"));
      }
      RenderCommand::StepClock { step } => self.clock.set_step(step),
    }
  }

  /// Draws a viewport into its window from now on, told at once why nothing draws where its GPU or window waits to be
  /// tried again.
  fn attach(&mut self, id: RenderViewportId, host: Arc<dyn RenderWindowHost>, sink: Box<dyn RenderEventSink>) {
    let window: u64 = host.get_key();
    let mut viewport: RenderViewport = RenderViewport::new(id, window, sink, Instant::now());

    // The others were told as it failed; the next try, which would tell this one, may be a minute away.
    if let Some(failure) = self.get_standing_failure(window) {
      viewport.get_page_mut().tell_failure(failure.get_reason());
    }

    self.hosts.entry(window).or_insert(host);
    self.viewports.insert(id, viewport);
    self.idle_since = None;
    // An attach after a stop keeps the thread drawing; the stop's answer goes unsent.
    self.stopping = None;
  }

  /// Has `edit` change the viewport `id`; one gone since is left out.
  fn edit_viewport(&mut self, id: RenderViewportId, edit: impl FnOnce(&mut RenderViewport)) {
    if let Some(viewport) = self.viewports.get_mut(&id) {
      edit(viewport);
    }
  }

  /// Draws with `settings` from the next frame.
  ///
  /// A changed backend or GPU takes effect at once: a running GPU restarts unless it already matches the choice, and a
  /// failed start retries without waiting. A change to the automatic GPU always restarts, since it may pick a different
  /// one. A choice that cannot start falls back as at any start.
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
  }

  /// The textures of the scene a viewport shows, none where it shows none or no GPU runs.
  fn describe_textures(&self, viewport: RenderViewportId) -> Vec<RenderTextureReport> {
    self
      .running
      .as_ref()
      .zip(self.get_shown_scene(viewport))
      .map(|(running, scene)| scene.describe_textures(&running.gpu.textures))
      .unwrap_or_default()
  }

  /// How far the scene a viewport asks to show has loaded, none before it is made.
  fn describe_load(&self, viewport: RenderViewportId) -> Option<RenderLoadReport> {
    let running: &RunningGpu = self.running.as_ref()?;
    let asked: RenderSceneId = self.get_asked_scene(viewport)?;

    Some(self.scenes.get(&asked)?.describe_load(asked, &running.gpu.textures))
  }

  /// What the running GPU holds, read to `detail`; none while no GPU runs.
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

    Some(Self::report_memory(&mut self.peak_allocated, &memory))
  }

  /// The scene a viewport asks to show now, as its world says it, ahead of the frame that catches up with it: so a poll
  /// after a switch never reads the scene before as the one asked for.
  fn get_asked_scene(&self, viewport: RenderViewportId) -> Option<RenderSceneId> {
    self
      .world
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .get_asked_scene(viewport)
  }

  /// The scene a viewport shows, none where it shows none.
  fn get_shown_scene(&self, viewport: RenderViewportId) -> Option<&LevelScene> {
    self.scenes.get(&self.viewports.get(&viewport)?.get_shown_scene()?)
  }
}
