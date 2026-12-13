use std::sync::Arc;
use std::time::{Duration, Instant};

use wgpu::util::StagingBelt;
use xrf_collections::{HashMap, HashSet};
use xrf_error::XrfResult;
use xrf_reflex::ReflexMarker;
use xrf_renderer_contract::{RenderFrameRate, RenderRect, RenderViewportId};
use xrf_renderer_core::{ExecutedGraph, GraphReport, PipelineCache};

use super::RenderThread;
use crate::capture::record::record_shot::RecordShot;
use crate::context::gpu_context::GpuContext;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::frame_upload::FrameUpload;
#[cfg(debug_assertions)]
use crate::frame::jitter_guard::JitterGuard;
use crate::frame::time_slicing::time_slice_owner::TimeSliceOwner;
use crate::frame::timing::frame_phases::FramePhases;
use crate::frame::timing::frame_statistics::FrameStatistics;
use crate::frame::timing::pacing::frame_pacing::FramePacing;
use crate::frame::timing::span::frame_span::FrameSpan;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::window::backdrop_uniform::BackdropUniform;
use crate::pass::window::ui_overlay_pass::UiOverlayPass;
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
use crate::window::display_target::DisplayTarget;
use crate::window::render_window::RenderWindow;
use crate::window::window_composition::WindowComposition;
use crate::window::window_frame::WindowFrame;
use crate::window::window_viewport::WindowViewport;

impl RenderThread {
  /// Failure log key for undrawable window UI overlays.
  const UNDRAWN_UI_OVERLAY: &'static str = "A window's ui_overlay cannot be drawn";

  /// Creates window `key`'s swapchain in `windows` if missing or lost, returning whether it has one. Failures retry
  /// after backoff and are logged once per change and reported to viewports.
  pub(super) fn open_window(
    &mut self,
    windows: &mut HashMap<u64, RenderWindow>,
    context: &GpuContext,
    key: u64,
  ) -> bool {
    // A lost surface is let go, so this frame draws into a new one.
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
          for viewport in self.viewports.values_mut().filter(|it| it.get_window() == key) {
            viewport.get_page_mut().recover();
          }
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

  /// Returns window `key`'s page backdrop from its first viewport's layout; the default before any layout arrives.
  pub(super) fn get_window_backdrop(&self, key: u64) -> BackdropUniform {
    self
      .viewports
      .values()
      .find(|viewport| viewport.get_window() == key)
      .and_then(RenderViewport::get_layout)
      .map(|layout| BackdropUniform::new(&layout.backdrop))
      .unwrap_or_default()
  }

  /// Prepares window `key`'s viewport UI overlays with `ui_overlay`, using `pipelines` for `format`; failures are
  /// logged once per change.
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

  /// Readies each window drawn this frame: swapchain configured for its current size (recreated if new or lost), or its
  /// stand-in where it is hidden and hidden windows are drawn; viewport layout, and page backdrop. Images are acquired
  /// later.
  fn ready_windows(&mut self, running: &mut RunningGpu, encoder: &mut FrameEncoder) -> Vec<WindowFrame> {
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

      // What a capture or a recording of the window draws into too, so none is made by the frame it is taken in. A
      // refusal is kept, and told by the composition of the frame that draws into it.
      for format in [DisplayTarget::CAPTURE.format, RecordShot::FORMAT] {
        let _ = self.build_display(gpu, format);
      }

      let Some(window) = surfaces.swapchains.get_mut(key) else {
        continue;
      };
      let shown: Option<(u32, u32)> = window.ready(&gpu.context, &frame_rate);
      // Hidden, it is composed into its stand-in where hidden windows are drawn.
      let unseen: Option<(u32, u32)> = match shown {
        None if self.is_drawn_hidden => window.ready_stand_in(&gpu.context.device),
        _ => None,
      };
      let size: Option<(u32, u32)> = shown.or(unseen);
      let drawn: Vec<WindowViewport> = self.list_drawn_viewports(*key, size);
      let Some((width, height)) = size else {
        if !drawn.is_empty() {
          windows.push(WindowFrame::new(*key, window, drawn));
        }

        continue;
      };
      // The page's backdrop around the viewports, and where a layout change has not reached the renderer yet.
      let backdrop: BackdropUniform = self.get_window_backdrop(*key);

      // A viewport over the whole window, as a full screen view is, hides the backdrop; the clear stands in for it.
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
        composition: if unseen.is_some() {
          WindowComposition::Unseen
        } else {
          WindowComposition::Shown
        },
        // A stand-in is always copied out of.
        is_copyable: unseen.is_some() || window.is_copyable(),
        width,
        height,
        clear: backdrop.get_clear(),
        is_backdrop_painted,
        ..WindowFrame::new(*key, window, drawn)
      });

      // Each viewport's UI overlay, its host's own interface, drawn over the whole window.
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

  /// The viewports window `key` draws at `size`, none of it while it shows nothing: each laid out in it, and each
  /// capturing however it is laid out, since a capture draws into a texture of its own.
  fn list_drawn_viewports(&self, key: u64, size: Option<(u32, u32)>) -> Vec<WindowViewport> {
    self
      .viewports
      .values()
      .filter(|viewport| viewport.get_window() == key)
      .filter_map(|viewport| {
        let shown: Option<WindowViewport> = size.and_then(|(width, height)| {
          Some(WindowViewport {
            id: viewport.get_id(),
            rect: viewport.get_layout()?.rect,
            shown: viewport.get_drawn_rect(width, height)?,
          })
        });

        shown.or_else(|| {
          viewport.is_capturing().then(|| WindowViewport {
            id: viewport.get_id(),
            rect: RenderRect::default(),
            shown: RenderRect::default(),
          })
        })
      })
      .collect()
  }

  /// Takes the next image of every low-latency window (`RenderWindowHost::is_low_latency`) before the frame reads its
  /// cameras, so the wait for the swapchain falls before they are read rather than after the frame is recorded; the
  /// frame then starts from the latest cameras the swapchain lets it draw. A window opens on a frame of its own first.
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

  /// How a limited frame rate paces the frames: their start timed exactly while any window is low latency, so the
  /// cameras are read as late as still lets the frame present on its step; slept a looser lead ahead otherwise.
  pub(super) fn get_pacing(&self) -> FramePacing {
    if self.hosts.values().any(|host| host.is_low_latency()) {
      FramePacing::LowLatency
    } else {
      FramePacing::Present
    }
  }

  /// Draws every window's viewports and returns whether they were presented, which paces the next frame.
  ///
  /// `update` is the frame's time before any window; `span` the latest frame's GPU time and render latency read back.
  pub(super) fn draw_windows(&mut self, update: Duration, span: Option<FrameSpan>, mut encoder: FrameEncoder) -> bool {
    let Some(mut running) = self.running.take() else {
      return false;
    };
    let windows: Vec<WindowFrame> = self.ready_windows(&mut running, &mut encoder);

    self.answer_unseen_picks(&windows);

    // With nothing to draw into, what the scenes took in still goes up.
    let is_presented: bool = if windows.is_empty() {
      let (commands, belt): (wgpu::CommandBuffer, StagingBelt) = encoder.finish();

      running.gpu.context.queue.submit([commands]);
      running.belt = Some(belt);

      false
    } else {
      self.draw_frame(&mut running, update, span, windows, encoder)
    };

    // Every window's pipelines are made as it is readied, so whatever is made after a drawn frame is made on first use.
    if is_presented {
      running.gpu.pipelines.mark_started();
    }

    self.running = Some(running);

    is_presented
  }

  /// Answers the picks of every viewport no window draws this frame, laid out nowhere or in a window with no image:
  /// there is nothing to pick in.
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

  /// Prepares, records, submits and presents the frame into `windows`; returns false where the frame was abandoned.
  fn draw_frame(
    &mut self,
    running: &mut RunningGpu,
    update: Duration,
    span: Option<FrameSpan>,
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

    let device: &wgpu::Device = &running.gpu.context.device;
    let mut copies: FrameCopies = FrameCopies {
      captures: self.take_captures(device, &windows),
      retried: Vec::new(),
      shots: self.take_capture_shots(device, &windows),
      sequences: self.take_sequence_shots(device, &windows, &frames),
      records: self.take_record_shots(device, &frames, started),
    };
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
    let SubmittedFrame { groups, index }: SubmittedFrame =
      self.submit_frame(running, executed, encoder, recording, acquired, &mut phases);
    // A frame presenting nothing has no swapchain to hold it back.
    let is_unpresented: bool = windows.iter().all(|window| window.image.is_none());
    let held: Duration = match index.filter(|_| is_unpresented) {
      Some(index) => running.unpresented.hold(&running.gpu.context.device, index),
      None => {
        running.unpresented.release();

        Duration::ZERO
      }
    };

    running.reflex.mark(self.latency_frame, ReflexMarker::RenderSubmitEnd);
    self.end_view_frames(frames, copies);

    let cpu: Duration = started.elapsed().saturating_sub(acquired + held);

    running.reflex.mark(self.latency_frame, ReflexMarker::PresentStart);
    self.present_windows(&running.gpu.context.queue, windows, phases, cpu, span, &groups);
    running.reflex.mark(self.latency_frame, ReflexMarker::PresentEnd);

    xrf_profiler::finish_frame!();

    true
  }

  /// Grants the frame's time-sliced work: each scene's light faces offered as every view of it asked for them, under
  /// the view recording them, then what was granted readied by each view, and each scene's light faces from its
  /// recording view's culling.
  fn commit_time_sliced(
    &mut self,
    gpu: &GpuState,
    frames: &[ReadiedView],
    recorders: &[SceneRecorder],
    encoder: &mut FrameEncoder,
  ) {
    for recorder in recorders {
      if let Some(scene) = self.scenes.get_mut(&recorder.scene) {
        self.time_slicer.set_owner(TimeSliceOwner::View(recorder.viewport));
        scene.offer_shadows(&mut self.time_slicer);
      }
    }

    self.time_slicer.grant();

    for frame in frames {
      let Some(viewport) = self.viewports.get_mut(&frame.viewport) else {
        continue;
      };
      let Some(scene) = viewport
        .get_shown_scene()
        .and_then(|scene_id| self.scenes.get(&scene_id))
      else {
        continue;
      };
      let Some(view) = viewport.get_drawn_view_mut() else {
        continue;
      };

      view.commit_time_sliced(scene, encoder, &self.time_slicer);
    }

    for recorder in recorders {
      let (Some(scene), Some(view)) = (
        self.scenes.get_mut(&recorder.scene),
        self
          .viewports
          .get_mut(&recorder.viewport)
          .and_then(RenderViewport::get_drawn_view_mut),
      ) else {
        continue;
      };

      view.commit_scene_shadows(scene, &gpu.context.device, encoder, &self.time_slicer);
    }

    // Each view's shadow culls hold every view of the frame now, the scene's light faces included.
    for frame in frames {
      let Some(viewport) = self.viewports.get_mut(&frame.viewport) else {
        continue;
      };
      let Some(scene) = viewport
        .get_shown_scene()
        .and_then(|scene_id| self.scenes.get(&scene_id))
      else {
        continue;
      };
      let Some(view) = viewport.get_drawn_view_mut() else {
        continue;
      };

      view.finish_shadow_culls(scene, &gpu.context.device, encoder);
    }
  }

  /// Prepares the present and overlay pipelines for the targets this frame draws into besides its windows: `copies` and
  /// recordings, whose formats were readied with each window already, so this finds them made.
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

  /// Builds the present and overlay pipelines drawing into `format`, unless they are built. A pipeline that fails to
  /// build is logged and its target left undrawn.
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

  /// Builds the present and overlay pipelines drawing into `format`, unless they are built, answering each one's result.
  fn build_display(&self, gpu: &mut GpuState, format: wgpu::TextureFormat) -> [XrfResult; 2] {
    let source: PipelineSource<'_> = PipelineSource {
      cache: &gpu.pipelines,
      device: &gpu.context.device,
      shaders: &self.shaders,
    };

    [gpu.present.prepare(source, format), gpu.overlay.prepare(source, format)]
  }

  /// Records the frame's graph and executes it: each viewport's frame; each window's image, acquired once every view's
  /// work is recorded (the wait for it, while the GPU still draws the last frame, comes after the frame's own work on the
  /// render thread) unless a low-latency window's was taken ahead of the frame; then each window composed and what
  /// `copies` takes copied out, its captures of a window that gave no image set aside for the next frame.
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
    // What the recorded passes draw into, so they outlive the recorder.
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

  /// Takes the image of each of `windows`, answering what the composition draws into for each, none where the surface
  /// gave none. A window not composed draws its viewports' captures alone and takes none; one composed unseen draws
  /// into its stand-in and takes none either.
  fn acquire_images(surfaces: &WindowSurfaces, windows: &mut [WindowFrame]) -> Vec<Option<wgpu::TextureView>> {
    windows
      .iter_mut()
      .map(|window| {
        let surface: Option<&RenderWindow> = surfaces.swapchains.get(&window.key);

        match window.composition {
          WindowComposition::Skipped => {}
          WindowComposition::Shown => {
            if let Some(surface) = surface {
              window.acquire(surface);
            }
          }
          WindowComposition::Unseen => {
            return surface
              .and_then(RenderWindow::get_stand_in)
              .map(|image| image.create_view(&Default::default()));
          }
        }

        window
          .image
          .as_ref()
          .map(|image| image.texture.create_view(&Default::default()))
      })
      .collect()
  }
}
