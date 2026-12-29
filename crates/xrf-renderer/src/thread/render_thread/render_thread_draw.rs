use std::sync::Arc;
use std::time::{Duration, Instant};

use wgpu::util::StagingBelt;
use xrf_collections::{HashMap, HashSet};
use xrf_error::XrfResult;
use xrf_reflex::ReflexMarker;
use xrf_renderer_contract::{RenderFrameRate, RenderRect, RenderViewportId};
use xrf_renderer_core::{ExecutedGraph, FrameEncoder, GraphReport, PipelineCache};

use super::RenderThread;
use crate::capture::record::record_shot::RecordShot;
use crate::context::gpu_context::GpuContext;
use crate::frame::frame_upload::FrameUpload;
#[cfg(debug_assertions)]
use crate::frame::jitter_guard::JitterGuard;
use crate::frame::readback::pool::readback_pool::ReadbackPool;
use crate::frame::time_slicing::time_slice_owner::TimeSliceOwner;
use crate::frame::timing::frame_phases::FramePhases;
use crate::frame::timing::frame_statistics::FrameStatistics;
use crate::frame::timing::pacing::frame_pacing::FramePacing;
use crate::frame::timing::pacing::submitted_frame_time::SubmittedFrameTime;
use crate::frame::timing::presented_frame::PresentedFrame;
use crate::frame::timing::span::frame_span::FrameSpan;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::thread::copies::frame_copies::FrameCopies;
use crate::thread::gpu::gpu_state::GpuState;
use crate::thread::gpu::running_gpu::RunningGpu;
use crate::thread::gpu::submitted_frame::SubmittedFrame;
use crate::thread::gpu::window_surfaces::WindowSurfaces;
use crate::thread::record::frame_recorder::FrameRecorder;
use crate::thread::retry_backoff::RetryBackoff;
use crate::thread::views::readied_view::ReadiedView;
use crate::thread::views::readied_views::ReadiedViews;
use crate::thread::views::scene_recorder::SceneRecorder;
use crate::viewport::render_viewport::RenderViewport;
use crate::viewport::ui_overlay::ui_overlay_pass::UiOverlayPass;
use crate::window::backdrop::backdrop_uniform::BackdropUniform;
use crate::window::display_target::DisplayTarget;
use crate::window::render_window::RenderWindow;
use crate::window::window_frame::WindowFrame;
use crate::window::window_image::WindowImage;
use crate::window::window_viewport::WindowViewport;

impl RenderThread {
  /// Failure log key of window UI overlays that cannot be drawn.
  const UNDRAWN_UI_OVERLAY: &'static str = "A window's ui_overlay cannot be drawn";

  /// Creates window `key`'s swapchain in `windows` if it is missing or lost, and returns whether it has one.
  ///
  /// A failure is retried after a backoff, logged once per change and reported to the window's viewports.
  pub(super) fn open_window(
    &mut self,
    windows: &mut HashMap<u64, RenderWindow>,
    context: &GpuContext,
    key: u64,
  ) -> bool {
    // A lost surface is dropped, so this frame draws into a new one.
    if windows.get(&key).is_some_and(RenderWindow::is_lost) {
      windows.remove(&key);
    }

    if windows.contains_key(&key) {
      return true;
    }

    let Some(host) = self.hosts.get(&key) else {
      return false;
    };

    if self.window_failures.get(&key).is_some_and(|failure| !failure.is_due()) {
      return false;
    }

    match RenderWindow::new(context, Arc::clone(host)) {
      Ok(created) => {
        windows.insert(key, created);

        if self.window_failures.remove(&key).is_some() {
          self.tell_recovery();
        }

        true
      }
      Err(error) => {
        let message: String = error.to_string();
        let is_new: bool = match self.window_failures.get_mut(&key) {
          Some(failure) => failure.fail(message.clone()),
          None => {
            self.window_failures.insert(key, RetryBackoff::new(message.clone()));

            true
          }
        };

        if is_new {
          log::error!("A window cannot be drawn into: {message}");
        }

        for viewport in self.viewports.values_mut().filter(|it| it.get_window() == key) {
          viewport.get_page_mut().tell_failure(&message);
        }

        false
      }
    }
  }

  /// Returns window `key`'s page backdrop from its first viewport's layout, or the default before any layout arrives.
  pub(super) fn get_window_backdrop(&self, key: u64) -> BackdropUniform {
    self
      .viewports
      .values()
      .find(|viewport| viewport.get_window() == key)
      .and_then(RenderViewport::get_layout)
      .map(|layout| BackdropUniform::new(&layout.backdrop))
      .unwrap_or_default()
  }

  /// Prepares the UI overlays of window `key`'s viewports, using `pipelines` for `format`; failures are logged once per
  /// change.
  pub(super) fn prepare_ui_overlays(
    &mut self,
    ui_overlay: &mut UiOverlayPass,
    upload: FrameUpload<'_>,
    pipelines: &PipelineCache,
    key: u64,
    format: wgpu::TextureFormat,
  ) {
    let FrameUpload { device, queue, encoder } = upload;

    for viewport in self.viewports.values_mut().filter(|it| it.get_window() == key) {
      match ui_overlay.prepare(
        device,
        queue,
        &mut *encoder,
        PipelineSource {
          cache: pipelines,
          device,
          shaders: &self.shaders,
        },
        format,
        viewport.get_ui_overlay_mut(),
      ) {
        Ok(()) => self.frame_failures.succeed(Self::UNDRAWN_UI_OVERLAY),
        Err(error) => self.frame_failures.fail(Self::UNDRAWN_UI_OVERLAY, &error),
      }
    }
  }

  /// Prepares each window drawn this frame: its configured swapchain, recreated when lost, or its offscreen image
  /// (`RenderWindow::ready`), its viewport layout and its page backdrop.
  ///
  /// Swapchain images are acquired later.
  fn ready_windows(&mut self, running: &mut RunningGpu, encoder: &mut FrameEncoder) -> Vec<WindowFrame> {
    xrf_profiler::scope!("prepare windows");

    let RunningGpu { gpu, surfaces, .. } = running;
    let frame_rate: RenderFrameRate = self.settings.frame_rate;
    let mut windows: Vec<WindowFrame> = Vec::new();
    let keys: Vec<u64> = self.hosts.keys().copied().collect();

    for key in &keys {
      if !self.open_window(&mut surfaces.swapchains, &gpu.context, *key) {
        continue;
      }

      let Some(target) = surfaces.swapchains.get(key).map(RenderWindow::get_target) else {
        continue;
      };
      let format: wgpu::TextureFormat = target.format;

      if let Err(error) = gpu.ensure_grid(&self.shaders, format) {
        self.frame_failures.fail("Viewport cannot be drawn", &error);

        continue;
      }

      self.frame_failures.succeed("Viewport cannot be drawn");

      self.prepare_display(gpu, format);

      // Captures and recordings draw into these formats, so their pipelines are built now rather than in the frame that
      // needs them. A failure is reported when a composition uses the format.
      for format in [DisplayTarget::CAPTURE.format, RecordShot::FORMAT] {
        let _ = self.build_display(gpu, format);
      }

      // The backdrop is drawn only when viewports leave part of the window uncovered, perhaps long after the first
      // frame.
      let _ = gpu.backdrop.build(
        PipelineSource {
          cache: &gpu.pipelines,
          device: &gpu.context.device,
          shaders: &self.shaders,
        },
        format,
      );

      let Some(window) = surfaces.swapchains.get_mut(key) else {
        continue;
      };
      let Some((width, height)) = window.ready(&gpu.context, &frame_rate, self.is_drawn_hidden) else {
        continue;
      };
      let drawn: Vec<WindowViewport> = self.list_drawn_viewports(*key, (width, height));
      // Backdrop for the area around the viewports and for layout changes the renderer has not received yet.
      let backdrop: BackdropUniform = self.get_window_backdrop(*key);

      // A viewport covering the whole window hides the backdrop, so the clear is enough.
      let window_rect: RenderRect = RenderRect {
        x: 0,
        y: 0,
        width,
        height,
      };
      let is_covered: bool = drawn.iter().any(|drawn| drawn.shown == window_rect);
      let is_backdrop_painted: bool = !is_covered
        && !backdrop.is_flat()
        && gpu
          .backdrop
          .prepare(
            &gpu.context.device,
            &mut *encoder,
            PipelineSource {
              cache: &gpu.pipelines,
              device: &gpu.context.device,
              shaders: &self.shaders,
            },
            format,
            window.get_backdrop_slot(),
            &backdrop,
          )
          .inspect_err(|error| self.frame_failures.fail("The page's backdrop cannot be drawn", error))
          .inspect(|()| self.frame_failures.succeed("The page's backdrop cannot be drawn"))
          .is_ok();

      windows.push(WindowFrame {
        clear: backdrop.get_clear(),
        is_backdrop_painted,
        ..WindowFrame::new(*key, window, (width, height), drawn)
      });

      // UI overlays, drawn over the whole window.
      self.prepare_ui_overlays(
        &mut surfaces.ui_overlay,
        FrameUpload {
          device: &gpu.context.device,
          queue: &gpu.context.queue,
          encoder: &mut *encoder,
        },
        &gpu.pipelines,
        *key,
        format,
      );
    }

    windows
  }

  /// Returns the viewports laid out in window `key` at the given size.
  ///
  /// A viewport whose level opens under its host's cover (`LevelScene::is_drawing_skipped`) is left out, so only UI
  /// overlays show there.
  fn list_drawn_viewports(&self, key: u64, (width, height): (u32, u32)) -> Vec<WindowViewport> {
    self
      .viewports
      .values()
      .filter(|viewport| viewport.get_window() == key)
      .filter(|viewport| {
        viewport
          .get_shown_scene()
          .and_then(|scene| self.scenes.get(&scene))
          .is_none_or(|scene| !scene.level.is_drawing_skipped())
      })
      .filter_map(|viewport| {
        Some(WindowViewport {
          id: viewport.get_id(),
          rect: viewport.get_layout()?.rect,
          shown: viewport.get_drawn_rect(width, height)?,
        })
      })
      .collect()
  }

  /// Acquires the next image of every low-latency window (`RenderWindowHost::is_low_latency`) before the frame reads
  /// its cameras.
  ///
  /// The wait for the swapchain then does not age the cameras. A window's first frame acquires its image normally.
  pub(super) fn acquire_low_latency_windows(&mut self) {
    let Some(RunningGpu { gpu, surfaces, .. }) = &mut self.running else {
      return;
    };

    for (key, host) in &self.hosts {
      if !host.is_low_latency() {
        continue;
      }

      if let Some(window) = surfaces.swapchains.get_mut(key) {
        window.acquire_ahead(&gpu.context, &self.settings.frame_rate);
      }
    }
  }

  /// Returns the pacing of a limited frame rate: low latency while any window asks for it, so that cameras are read as
  /// late as possible.
  pub(super) fn get_pacing(&self) -> FramePacing {
    if self.hosts.values().any(|host| host.is_low_latency()) {
      FramePacing::LowLatency
    } else {
      FramePacing::Standard
    }
  }

  /// Draws the viewports of every window and returns whether anything was presented, which paces the next frame.
  ///
  /// `update` is the time the frame took before this call, and `spans` the GPU times read back, oldest first.
  pub(super) fn draw_windows(&mut self, update: Duration, spans: &[FrameSpan], mut encoder: FrameEncoder) -> bool {
    let Some(mut running) = self.running.take() else {
      return false;
    };
    let windows: Vec<WindowFrame> = self.ready_windows(&mut running, &mut encoder);

    self.answer_unseen_picks(&windows);

    // With nothing to draw into, the scenes' uploads are still submitted. Captures draw into their own textures, so
    // they need a frame.
    let is_presented: bool = if windows.is_empty() && !self.is_capturing() {
      xrf_profiler::scope!("submit");

      let (commands, belt): (wgpu::CommandBuffer, StagingBelt) = encoder.finish();

      running.gpu.context.queue.submit([commands]);
      running.belt = Some(belt);

      false
    } else {
      self.draw_frame(&mut running, update, spans, windows, encoder)
    };

    // Window pipelines are built when a window is prepared, so any created after a presented frame counts as late.
    if is_presented {
      running.gpu.pipelines.mark_started();
    }

    self.running = Some(running);

    is_presented
  }

  /// Answers the picks of viewports that no window draws this frame with nothing.
  fn answer_unseen_picks(&mut self, windows: &[WindowFrame]) {
    let seen: HashSet<RenderViewportId> = windows
      .iter()
      .flat_map(|window| window.drawn.iter().map(|drawn| drawn.id))
      .collect();

    for viewport in self.viewports.values_mut() {
      if !seen.contains(&viewport.get_id()) {
        viewport.answer_picks_unseen();
      }
    }
  }

  /// Prepares, records, submits and presents the frame into `windows`, and returns `false` when it was abandoned.
  fn draw_frame(
    &mut self,
    running: &mut RunningGpu,
    update: Duration,
    spans: &[FrameSpan],
    mut windows: Vec<WindowFrame>,
    mut encoder: FrameEncoder,
  ) -> bool {
    let started: Instant = Instant::now();
    let mut phases: FramePhases = FramePhases {
      update,
      ..FramePhases::default()
    };
    let ReadiedViews { frames, recorders }: ReadiedViews =
      self.ready_views(&mut running.gpu, &windows, &mut encoder, &mut phases);

    self.commit_time_sliced(&running.gpu, &frames, &recorders, &mut encoder);

    let readbacks: &ReadbackPool = &running.gpu.readbacks;
    let mut copies: FrameCopies = FrameCopies {
      captures: self.take_captures(readbacks, &windows),
      retried: Vec::new(),
      shots: self.take_capture_shots(readbacks, &frames),
      sequences: self.take_sequence_shots(readbacks, &windows, &frames),
      records: self.take_record_shots(readbacks, &frames, started),
    };

    readbacks.end_frame();
    let composing: Instant = Instant::now();

    if !frames.is_empty() {
      self.prepare_composition(&mut running.gpu, &copies);
    }

    phases.compose = composing.elapsed();

    running.runtime.timer.set_enabled(self.settings.is_gpu_timed);
    running.runtime.timer.set_tag(self.time_slicer.get_frame());

    let recording: Instant = Instant::now();
    let recorded: XrfResult<ExecutedGraph> = self.record_frame(running, &mut windows, &frames, &mut copies, started);

    self.retry_captures(std::mem::take(&mut copies.retried));

    let executed: ExecutedGraph = match recorded {
      Ok(executed) => {
        self.frame_failures.succeed(Self::UNDRAWN_FRAME);
        self.frame_failures.succeed(Self::UNSUBMITTED_UPLOADS);

        executed
      }
      Err(error) => {
        self.abandon_frame(running, encoder, frames, &recorders, copies, &error);
        Self::present_abandoned(&running.gpu.context, windows);

        return false;
      }
    };
    let acquired: Duration = windows.iter().map(|window| window.acquire).sum();
    let SubmittedFrame { groups, index, paced }: SubmittedFrame =
      self.submit_frame(running, executed, encoder, recording, acquired, &mut phases);
    // Without a present no swapchain limits this frame.
    let is_unpresented: bool = !windows
      .iter()
      .any(|window| matches!(window.image, Some(WindowImage::Swapchain(_))));
    let submitted: Option<SubmittedFrameTime> = index.clone().map(|index| SubmittedFrameTime {
      index,
      at: Instant::now(),
      took: phases.submit,
    });

    match submitted.filter(|_| !is_unpresented) {
      Some(submitted) => running.just_in_time.note_submitted(submitted),
      None => running.just_in_time.release(),
    }

    let held: Duration = match index.filter(|_| is_unpresented) {
      // A lost device has nothing left to finish.
      Some(_) if running.gpu.context.is_lost() => Duration::ZERO,
      Some(index) => running.unpresented.hold(&running.gpu.context.device, index),
      None => {
        running.unpresented.release();

        Duration::ZERO
      }
    };

    running.mark_reflex(self.latency_frame, ReflexMarker::RenderSubmitEnd);
    self.end_view_frames(frames, copies);

    let cpu: Duration = started.elapsed().saturating_sub(acquired + held + paced);

    if !is_unpresented {
      self.hold_present(running);
      running.mark_reflex(self.latency_frame, ReflexMarker::PresentStart);
    }

    self.present_windows(
      &running.gpu.context.queue,
      windows,
      PresentedFrame {
        tag: self.time_slicer.get_frame(),
        frame_rate: self.get_frame_rate(),
        cpu,
        phases,
        spans,
        groups: &groups,
      },
    );

    if !is_unpresented {
      running.mark_reflex(self.latency_frame, ReflexMarker::PresentEnd);
    }

    xrf_profiler::finish_frame!();

    true
  }

  /// Grants the frame's time-sliced work and readies what was granted.
  ///
  /// Each scene's light faces are offered as its views requested them, under the view that records the scene, and are
  /// readied from that view's culling.
  fn commit_time_sliced(
    &mut self,
    gpu: &GpuState,
    frames: &[ReadiedView],
    recorders: &[SceneRecorder],
    encoder: &mut FrameEncoder,
  ) {
    xrf_profiler::scope!("commit time-sliced work");

    for recorder in recorders {
      if let Some(scene) = self.scenes.get_mut(&recorder.scene) {
        self.time_slicer.set_owner(TimeSliceOwner::View(recorder.view));
        scene.light_shadows.offer(&mut self.time_slicer);
      }
    }

    self.time_slicer.grant();

    for frame in frames {
      let Some(viewport) = self.viewports.get_mut(&frame.id.get_viewport()) else {
        continue;
      };
      let Some(scene) = viewport
        .get_shown_scene()
        .and_then(|scene_id| self.scenes.get(&scene_id))
      else {
        continue;
      };
      let Some(view) = viewport.get_view_mut(frame.id) else {
        continue;
      };

      view.commit_time_sliced(&scene.level, encoder, &self.time_slicer);
    }

    for recorder in recorders {
      let (Some(scene), Some(view)) = (
        self.scenes.get_mut(&recorder.scene),
        self
          .viewports
          .get_mut(&recorder.view.get_viewport())
          .and_then(|viewport| viewport.get_view_mut(recorder.view)),
      ) else {
        continue;
      };

      view.commit_scene_shadows(scene, &gpu.context.device, encoder, &self.time_slicer);
    }

    // Each view's shadow culls now hold all of the frame's shadow views, including the scene's light faces.
    for frame in frames {
      let Some(viewport) = self.viewports.get_mut(&frame.id.get_viewport()) else {
        continue;
      };
      let Some(scene) = viewport
        .get_shown_scene()
        .and_then(|scene_id| self.scenes.get(&scene_id))
      else {
        continue;
      };
      let Some(view) = viewport.get_view_mut(frame.id) else {
        continue;
      };

      view.finish_shadow_culls(&scene.level, &gpu.context.device, encoder);
    }
  }

  /// Prepares the present and overlay pipelines for the formats of `copies`; they were built with the windows, so this
  /// finds them ready.
  fn prepare_composition(&mut self, gpu: &mut GpuState, copies: &FrameCopies) {
    let is_drawn_apart: bool = copies.captures.iter().any(|copy| copy.capture.is_screenshot())
      || !copies.shots.is_empty()
      || !copies.sequences.is_empty();
    let targets: HashSet<DisplayTarget> = is_drawn_apart
      .then_some(DisplayTarget::CAPTURE)
      .into_iter()
      .chain((!copies.records.is_empty()).then_some(DisplayTarget {
        format: RecordShot::FORMAT,
      }))
      .collect();

    for DisplayTarget { format } in targets {
      self.prepare_display(gpu, format);
    }
  }

  /// Builds the present and overlay pipelines for `format` if needed; a failure is logged and leaves the target
  /// undrawn.
  fn prepare_display(&mut self, gpu: &mut GpuState, format: wgpu::TextureFormat) {
    let [presented, overlaid]: [XrfResult; 2] = self.build_display(gpu, format);

    match presented {
      Ok(()) => self.frame_failures.succeed("Level viewport cannot be presented"),
      Err(error) => self.frame_failures.fail("Level viewport cannot be presented", &error),
    }

    match overlaid {
      Ok(()) => self.frame_failures.succeed("Level overlays cannot be drawn"),
      Err(error) => self.frame_failures.fail("Level overlays cannot be drawn", &error),
    }
  }

  /// Builds the present and overlay pipelines for `format` if needed, and returns the result of each.
  fn build_display(&self, gpu: &mut GpuState, format: wgpu::TextureFormat) -> [XrfResult; 2] {
    let source: PipelineSource<'_> = PipelineSource {
      cache: &gpu.pipelines,
      device: &gpu.context.device,
      shaders: &self.shaders,
    };

    [gpu.present.prepare(source, format), gpu.overlay.prepare(source, format)]
  }

  /// Records and executes the frame's graph: the views' frames, then the windows composed of them, then the copies in
  /// `copies`.
  ///
  /// Window images are acquired only after all views are recorded, so the wait for them comes after the frame's own CPU
  /// work; low-latency windows acquired theirs earlier. Captures of a window without an image are set aside for the
  /// next frame.
  fn record_frame(
    &mut self,
    running: &mut RunningGpu,
    windows: &mut [WindowFrame],
    frames: &[ReadiedView],
    copies: &mut FrameCopies,
    started: Instant,
  ) -> XrfResult<ExecutedGraph> {
    xrf_profiler::scope!("record");

    let RunningGpu {
      gpu, runtime, surfaces, ..
    } = running;
    // Render targets of the recorded passes, which must outlive the recorder.
    let mut targets: Vec<Option<wgpu::TextureView>> = Vec::with_capacity(windows.len());
    let mut recorder: FrameRecorder<'_, '_> = FrameRecorder::new(&self.viewports, gpu, runtime);

    {
      xrf_profiler::scope!("record views");

      recorder.record_views(frames, &self.scenes, &self.shaders);
    }

    {
      xrf_profiler::scope!("acquire images");

      targets.extend(Self::acquire_images(surfaces, windows));
    }

    {
      xrf_profiler::scope!("declare windows");

      copies.keep_captures(windows, |viewport| recorder.is_drawn(viewport));
      recorder.declare_windows(windows, &targets, surfaces, &copies.captures);
      recorder.declare_copies(copies);
    }

    let graph_report: &mut Option<(Instant, GraphReport)> = &mut self.graph_report;
    #[cfg(debug_assertions)]
    let jitter_guard: &mut JitterGuard = &mut self.jitter_guard;

    recorder.execute(
      &self.settings.graph.to_options(),
      self.frame_threads.get_pool(),
      |compiled| {
        if graph_report
          .as_ref()
          .is_none_or(|(described, _)| started.duration_since(*described) >= FrameStatistics::REPORT_INTERVAL)
        {
          let report: GraphReport = compiled.describe();

          #[cfg(debug_assertions)]
          jitter_guard.watch(&report);
          *graph_report = Some((started, report));
        }
      },
    )
  }

  /// Acquires the image of each window and returns its view, or `None` where the surface gave no image.
  fn acquire_images(surfaces: &WindowSurfaces, windows: &mut [WindowFrame]) -> Vec<Option<wgpu::TextureView>> {
    windows
      .iter_mut()
      .map(|window| {
        window.acquire(surfaces.swapchains.get(&window.key)?);

        window.image.as_ref().map(WindowImage::create_view)
      })
      .collect()
  }
}
