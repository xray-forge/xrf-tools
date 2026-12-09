use std::sync::PoisonError;
use std::sync::mpsc::Sender;
use std::time::Instant;

use xrf_error::{XrfError, XrfResult};

use super::RenderThread;
use crate::capture::capture_event::CaptureEvent;
use crate::capture::capture_job::CaptureJob;
use crate::capture::capture_plan::CapturePlan;
use crate::capture::record::record_event::RecordEvent;
use crate::capture::record::record_job::RecordJob;
use crate::capture::sequence::sequence_event::SequenceEvent;
use crate::capture::sequence::sequence_job::SequenceJob;
use crate::contract::capture::render_sequence_capture::RenderSequenceCapture;
use crate::contract::report::frame::render_frame_report::RenderFrameReport;
use crate::contract::report::frame::render_memory_report::RenderMemoryReport;
use crate::contract::report::frame::render_viewport_job::RenderViewportJob;
use crate::contract::report::load::render_load_report::RenderLoadReport;
use crate::contract::report::texture::render_texture_report::RenderTextureReport;
use crate::contract::settings::gpu::render_backend::RenderBackend;
use crate::contract::viewport::render_pick::RenderPick;
use crate::contract::viewport::render_viewport_id::RenderViewportId;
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
      RenderCommand::Attach { id, host, sink } => {
        let window: u64 = host.get_key();
        let mut viewport: RenderViewport = RenderViewport::new(id, window, sink, Instant::now());

        // The others were told as it failed; the next try, which would tell this one, may be a minute away.
        if let Some(failure) = self.get_standing_failure(window) {
          viewport.fail(failure.get_reason());
        }

        self.hosts.entry(window).or_insert(host);
        self.viewports.insert(id, viewport);
        self.idle_since = None;
        // An attach after a stop keeps the thread drawing; the stop's answer goes unsent.
        self.stopping = None;
      }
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
      RenderCommand::Layout { id, layout } => {
        if let Some(viewport) = self.viewports.get_mut(&id) {
          viewport.lay_out(layout);
        }
      }
      // Taken in at the next frame that builds no passes, as a shader read from disk is.
      RenderCommand::ShaderOverrides { modules } => self.shader_overrides = Some(modules),
      RenderCommand::ReloadTextures { names } => {
        if let Some(RunningGpu { gpu, .. }) = &mut self.running {
          gpu.textures.reload(&names);
          gpu.weather_textures.reload(&names);
        }
      }
      RenderCommand::Settings { settings } => {
        // A changed backend or GPU takes effect at once: a running GPU restarts unless it already matches the choice,
        // and a failed start retries without waiting. A change to the automatic GPU always restarts, since it may pick
        // a different one. A choice that cannot start falls back as at any start.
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

        self.affinity.apply(settings.thread_affinity);
        self.settings = settings;
      }
      RenderCommand::Options { id, options } => {
        if let Some(viewport) = self.viewports.get_mut(&id) {
          viewport.set_options(*options);
        }
      }
      RenderCommand::Overlays { id, overlays, scene } => {
        if let Some(viewport) = self.viewports.get_mut(&id) {
          viewport.set_overlays(overlays, scene);
        }
      }
      RenderCommand::UiOverlay { id, ui_overlay } => {
        if let Some(viewport) = self.viewports.get_mut(&id) {
          viewport.get_ui_overlay_mut().set(ui_overlay);
        }
      }
      RenderCommand::UiOverlayTextures { id, textures } => {
        if let Some(viewport) = self.viewports.get_mut(&id) {
          viewport.get_ui_overlay_mut().change_textures(textures);
        }
      }
      RenderCommand::Selection { id, selection } => {
        if let Some(viewport) = self.viewports.get_mut(&id) {
          viewport.select(selection);
        }
      }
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
          None => {
            let _ = pick.reply.send(Ok(RenderPick { frame: 0, hit: None }));
          }
        }
      }
      RenderCommand::DescribeTextures { id, reply } => {
        let described: Vec<RenderTextureReport> = self
          .running
          .as_ref()
          .map(|running| &running.gpu)
          .zip(self.get_shown_scene(id))
          .map(|(gpu, scene)| scene.describe_textures(&gpu.textures))
          .unwrap_or_default();

        let _ = reply.send(described);
      }
      RenderCommand::DescribeLoad { id, reply } => {
        let described: Option<RenderLoadReport> = self
          .running
          .as_ref()
          .map(|running| &running.gpu)
          .zip(
            self
              .get_asked_scene(id)
              .and_then(|asked| Some((asked, self.scenes.get(&asked)?))),
          )
          .map(|(gpu, (asked, scene))| scene.describe_load(asked, &gpu.textures));

        let _ = reply.send(described);
      }
      RenderCommand::DescribeFrame { id, reply } => {
        let described: Option<RenderFrameReport> = self
          .viewports
          .get(&id)
          .and_then(RenderViewport::get_frame_report)
          .cloned();

        let _ = reply.send(described);
      }
      RenderCommand::DescribeMemory { reply } => {
        let described: Option<RenderMemoryReport> = self.running.as_ref().map(|running| {
          RenderMemoryReport::of(Self::read_allocator_report(
            &mut self.allocator_report,
            &running.gpu.context.adapter,
            &running.gpu.context.device,
            Instant::now(),
          ))
        });

        let _ = reply.send(described);
      }
      RenderCommand::LocateSpawnObject { id, object, reply } => {
        let sphere: Option<[f32; 4]> = self
          .get_shown_scene(id)
          .and_then(|scene| scene.get_object_sphere(object))
          .map(|sphere| sphere.to_array());

        let _ = reply.send(sphere);
      }
      RenderCommand::Capture { id, reply } => {
        if let Some(viewport) = self.viewports.get_mut(&id) {
          viewport.ask_capture(reply);
        }
      }
      RenderCommand::Screenshot { id, screenshot, reply } => {
        if let Some(viewport) = self.viewports.get_mut(&id) {
          viewport.ask_screenshot(PendingScreenshot { screenshot, reply });
        }
      }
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
        if let Some(viewport) = self.viewports.get_mut(&id) {
          viewport.stop_record("The recording was stopped");
        }
      }
      RenderCommand::StepClock { step } => self.clock.set_step(step),
    }
  }

  /// A refusal naming the running long job (recording, sequence, map or cubemap capture); none while none runs.
  ///
  /// One long job runs at a time over all viewports: a sequence paces every scene's clock and a capture replaces its
  /// viewport's frames. Screenshots run beside any.
  fn find_running_job(&self) -> Option<String> {
    self.viewports.values().find_map(|viewport| {
      let id: u32 = viewport.get_id().0;

      viewport.get_job().map(|job| match job {
        RenderViewportJob::Recording => format!("Viewport {id} is being recorded"),
        RenderViewportJob::Sequence => format!("Viewport {id} draws a sequence"),
        RenderViewportJob::Capture => format!("Viewport {id} captures a level map or cubemap"),
      })
    })
  }

  /// Starts recording a viewport, or sends a refusal to `events`: the viewport is gone, another long job runs, or the
  /// size is zero or past the GPU's largest texture.
  fn begin_record(&mut self, id: RenderViewportId, size: (u32, u32), events: Sender<RecordEvent>) {
    let most: u32 = self.get_most_texture();
    let refusal: Option<String> = match self.viewports.get(&id) {
      None => Some(format!("Viewport {} is no longer drawn", id.0)),
      Some(_) if size.0 == 0 || size.1 == 0 || size.0 > most || size.1 > most => Some(format!(
        "A recording is 1 to {most} pixels a side, not {}×{}",
        size.0, size.1
      )),
      Some(_) => self.find_running_job(),
    };

    if let Some(refusal) = refusal {
      let _ = events.send(RecordEvent::Stopped {
        error: XrfError::invalid(refusal),
      });

      return;
    }

    if let Some(viewport) = self.viewports.get_mut(&id) {
      viewport.start_record(RecordJob::new(size, events));
    }
  }

  /// Starts a viewport's sequence, or sends a refusal to `events`: the viewport is gone or shows no level, another long
  /// job runs, or the sequence is invalid.
  fn begin_sequence(&mut self, id: RenderViewportId, sequence: RenderSequenceCapture, events: Sender<SequenceEvent>) {
    let refusal: Option<String> = match self.viewports.get(&id) {
      None => Some(format!("Viewport {} is no longer drawn", id.0)),
      Some(viewport) if viewport.get_shown_scene().is_none() => {
        Some(format!("Viewport {} shows no level to sequence", id.0))
      }
      Some(_) => self.find_running_job(),
    };

    if let Some(refusal) = refusal {
      let _ = events.send(SequenceEvent::Stopped {
        error: XrfError::invalid(refusal),
      });

      return;
    }

    match (SequenceJob::new(sequence, events.clone()), self.viewports.get_mut(&id)) {
      (Ok(job), Some(viewport)) => viewport.start_sequence(job),
      (Err(error), _) => {
        let _ = events.send(SequenceEvent::Stopped { error });
      }
      (Ok(_), None) => {}
    }
  }

  /// The pixels on a side of the GPU's largest texture, or what every GPU draws before one is there.
  fn get_most_texture(&self) -> u32 {
    self
      .get_context()
      .map_or(wgpu::Limits::default().max_texture_dimension_2d, |context| {
        context.device.limits().max_texture_dimension_2d
      })
  }

  /// Starts a viewport's capture as `plan` plans it, or sends a refusal to `events`: the viewport is gone or shows no
  /// level, another long job runs, or the plan fails.
  fn begin_capture(
    &mut self,
    id: RenderViewportId,
    events: Sender<CaptureEvent>,
    plan: impl FnOnce(&RenderViewport) -> XrfResult<CapturePlan>,
  ) {
    let planned: XrfResult<CapturePlan> = match self.viewports.get(&id) {
      None => Err(XrfError::invalid(format!("Viewport {} is no longer drawn", id.0))),
      Some(viewport) if viewport.get_shown_scene().is_none() => Err(XrfError::invalid(format!(
        "Viewport {} shows no level to capture",
        id.0
      ))),
      Some(viewport) => match self.find_running_job() {
        Some(running) => Err(XrfError::invalid(running)),
        None => plan(viewport),
      },
    };

    match (planned, self.viewports.get_mut(&id)) {
      (Ok(plan), Some(viewport)) => viewport.start_capture(CaptureJob::new(plan, events)),
      (Err(error), _) => {
        let _ = events.send(CaptureEvent::Stopped { error });
      }
      (Ok(_), None) => {}
    }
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
