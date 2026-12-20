use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

use xrf_cache::DerivedDataCache;
use xrf_collections::{HashMap, HashSet};
use xrf_renderer_contract::{
  LibraryLocator, RenderFrameRate, RenderRetainId, RenderSceneId, RenderSettings, RenderViewportId, RenderWindowHost,
  RenderWorld,
};
use xrf_renderer_core::GraphReport;
use xrf_streaming::LoadWorkers;

#[cfg(debug_assertions)]
use crate::frame::jitter_guard::JitterGuard;
use crate::frame::time_slicing::time_slice_budget::TimeSliceBudget;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::frame::timing::frame_clock::FrameClock;
use crate::frame::timing::pacing::frame_pacer::FramePacer;
use crate::frame::timing::pacing::undrawn_pacer::UndrawnPacer;
use crate::scene::level::level_scene::LevelScene;
use crate::scene::streaming_pool::StreamingPool;
use crate::shader::shader_library::ShaderLibrary;
use crate::shader::shader_watcher::ShaderWatcher;
use crate::thread::frame_failure_log::FrameFailureLog;
use crate::thread::frame_threads::FrameThreads;
use crate::thread::gpu::running_gpu::RunningGpu;
use crate::thread::gpu::starting_gpu::StartingGpu;
use crate::thread::queue::render_command::RenderCommand;
use crate::thread::queue::render_device_state::RenderDeviceState;
use crate::thread::queue::render_hosts::RenderHosts;
use crate::thread::queue::render_link::RenderLink;
use crate::thread::retry_backoff::RetryBackoff;
use crate::thread::views::reopening_scenes::ReopeningScenes;
use crate::view::scene_view::SceneView;
use crate::viewport::render_viewport::RenderViewport;

mod render_thread_capture;
mod render_thread_commands;
mod render_thread_draw;
mod render_thread_frame;
mod render_thread_jobs;
mod render_thread_lifecycle;
mod render_thread_reflex;
mod render_thread_starting;
mod render_thread_submit;
mod render_thread_views;

/// The longest a limited rate sleeps between looks at its commands while it waits for the next frame. The sleep is
/// high resolution, where a channel's timeout rounds up to the system timer's tick of about 16 milliseconds.
const PACING_POLL: Duration = Duration::from_millis(1);

/// How long the GPU is kept once no viewport or retain is left, so a view shown again soon starts at once.
const IDLE_STOP: Duration = Duration::from_secs(5);

/// How often the streaming pools let go of what no level uses any more and passes them.
const POOL_SWEEP: Duration = Duration::from_secs(2);

/// The render thread: owns the GPU and every viewport, and is the only place GPU work happens.
pub(crate) struct RenderThread {
  receiver: Receiver<RenderCommand>,
  /// What the queue shares with the thread, held weakly: once the last queue goes, so does its sender, and the thread
  /// stops as its channel disconnects.
  link: Weak<Mutex<RenderLink>>,
  settings: RenderSettings,
  /// Whether the application is in the background, which paces frames by the frame rate's background limit.
  is_background: bool,
  /// Whether a hidden window's viewports are still drawn, into an image in place of its own
  /// (`RenderCommand::DrawHidden`).
  is_drawn_hidden: bool,
  workers: LoadWorkers,
  /// Where this thread runs and the pool its frame's parallel work runs on, as `settings.thread_affinity` asks.
  frame_threads: FrameThreads,
  /// Where the application ships the native libraries the GPU loads when it starts.
  libraries: Arc<dyn LibraryLocator>,
  /// Where the driver's compiled pipelines are kept between runs, none where nothing keeps them.
  derived_data: Option<Arc<dyn DerivedDataCache>>,
  /// Where the device it draws on is recorded, kept by its queue across threads.
  device: Arc<RenderDeviceState>,
  /// The world it draws, asked for each viewport's frame.
  world: Arc<Mutex<dyn RenderWorld>>,
  shaders: ShaderLibrary,
  /// Shader overrides sent and not yet taken in: they are at the next frame that builds no passes.
  shader_overrides: Option<BTreeMap<String, String>>,
  /// GPU while its passes build, drawing only window UI overlays; `None` once running.
  starting: Option<StartingGpu>,
  /// The GPU and what the frames keep on it, while it runs.
  running: Option<RunningGpu>,
  /// What the last described frame's graph came to, and when it was described: as often as the viewports report.
  graph_report: Option<(Instant, GraphReport)>,
  /// What reads the jittered frame after a resolve in the graphs described, warned of once; a development check, kept
  /// out of the release builds.
  #[cfg(debug_assertions)]
  jitter_guard: JitterGuard,
  /// The most the renderer held allocated on the GPU at any memory report or ask since it started.
  peak_allocated: Option<u64>,
  /// What every view and scene draws once in so many frames, granted once a frame within the budget the frames'
  /// headroom leaves.
  time_slicer: TimeSliceScheduler,
  time_slice_budget: TimeSliceBudget,
  /// Why the GPU last failed to start, and when it is tried again.
  failure: Option<RetryBackoff>,
  /// Why a window last could not be drawn into, and when it is tried again, by its key.
  window_failures: HashMap<u64, RetryBackoff>,
  /// The windows viewports are drawn into, by their key.
  hosts: HashMap<u64, Arc<dyn RenderWindowHost>>,
  viewports: BTreeMap<RenderViewportId, RenderViewport>,
  /// The scenes the world streams, each drawn by every viewport showing it; one the world let go is kept while a
  /// viewport still shows it.
  scenes: HashMap<RenderSceneId, LevelScene>,
  /// The scenes viewports showed when the GPU was let go, held back until they are whole again.
  reopening: ReopeningScenes,
  /// Retains keeping the GPU started while no viewport draws.
  retains: BTreeSet<RenderRetainId>,
  /// When the last viewport or retain went; none while either is left.
  idle_since: Option<Instant>,
  last_frame: Instant,
  /// The time every scene's frames are drawn at, which a tool may step; a sequence paces its own while it draws. When
  /// the last frame was drawn on whichever paced it.
  clock: FrameClock,
  drawn_at: Instant,
  /// When a limited rate's frames start and present: each presented at its due, the next started a lead ahead of it.
  pacer: FramePacer,
  /// The number NVIDIA Reflex knows the frame drawn now by, strictly increasing over the thread's life, across GPUs.
  latency_frame: u64,
  /// When each window last called present, which is what a frame's interval is measured from.
  last_present: HashMap<u64, Instant>,
  /// Tells a debug build when a shader file was written, which it reads the shaders again for.
  shader_watcher: ShaderWatcher,
  /// When the streaming pools were last swept.
  pools_swept: Instant,
  /// The pool the textures no scene samples any more are kept within.
  texture_pool: StreamingPool,
  /// The pool the scenes the world released are kept within, by their sectors' bytes.
  geometry_pool: StreamingPool,
  /// The released scenes the last sweep let go, which the world is told of with the next frame's feedback.
  evicted_scenes: HashSet<RenderSceneId>,
  /// Who asked the thread to stop at once, answered once it stopped.
  stopping: Option<Sender<()>>,
  /// Per-frame repeating failures (frame, grid, composition), logged once until they change.
  frame_failures: FrameFailureLog,
}

impl RenderThread {
  pub(crate) fn new(
    receiver: Receiver<RenderCommand>,
    link: Weak<Mutex<RenderLink>>,
    settings: RenderSettings,
    shaders: ShaderLibrary,
    workers: LoadWorkers,
    RenderHosts {
      libraries,
      world,
      derived_data,
      device,
    }: RenderHosts,
  ) -> Self {
    let now: Instant = Instant::now();

    Self {
      receiver,
      link,
      settings,
      is_background: false,
      is_drawn_hidden: false,
      frame_threads: FrameThreads::new(&workers),
      workers,
      libraries,
      world,
      derived_data,
      device,
      shaders,
      shader_overrides: None,
      starting: None,
      running: None,
      graph_report: None,
      #[cfg(debug_assertions)]
      jitter_guard: JitterGuard::default(),
      peak_allocated: None,
      time_slicer: TimeSliceScheduler::new(),
      time_slice_budget: TimeSliceBudget::default(),
      failure: None,
      window_failures: HashMap::new(),
      hosts: HashMap::new(),
      viewports: BTreeMap::new(),
      scenes: HashMap::new(),
      reopening: ReopeningScenes::default(),
      retains: BTreeSet::new(),
      idle_since: Some(now),
      last_frame: now,
      clock: FrameClock::default(),
      drawn_at: now,
      pacer: FramePacer::default(),
      latency_frame: 0,
      last_present: HashMap::new(),
      shader_watcher: ShaderWatcher::new(&ShaderLibrary::get_source_root()),
      pools_swept: now,
      texture_pool: StreamingPool::new("textures"),
      geometry_pool: StreamingPool::new("level sectors"),
      evicted_scenes: HashSet::new(),
      stopping: None,
      frame_failures: FrameFailureLog::default(),
    }
  }

  /// Runs until idle past `IDLE_STOP` or asked to stop, drawing paced frames while any viewport draws, running undrawn
  /// ones while viewports draw nothing (`UndrawnPacer`), and handling commands between them.
  pub(crate) fn run(mut self) {
    log::info!("Render thread started");
    self.frame_threads.apply(self.settings.thread_affinity);

    'running: loop {
      let is_drawing: bool = self.is_drawing();

      if is_drawing {
        // A limited rate waits until the next frame starts, a lead ahead of its due, hearing commands meanwhile.
        loop {
          if !self.handle_waiting() {
            break 'running;
          }

          let left: Duration = self
            .pacer
            .get_start(self.get_frame_rate().get_interval())
            .map_or(Duration::ZERO, |start| start.saturating_duration_since(Instant::now()));

          if left.is_zero() {
            break;
          }

          // Slept: the start need not be exact, the lead's margin taking in a late wake, as the present's wait is.
          std::thread::sleep(left.min(PACING_POLL));
        }
      } else if !self.viewports.is_empty() {
        // Viewports drawing nothing still run undrawn frames at the frame rate in force, hearing commands meanwhile,
        // none of which puts the frame off.
        let interval: Option<Duration> = self.get_frame_rate().get_interval();

        if let Some(wait) = UndrawnPacer::get_wait(self.last_frame, interval, Instant::now()) {
          match self.receiver.recv_timeout(wait) {
            Ok(command) => self.handle(command),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break 'running,
          }

          // A stop asked for is taken at once; otherwise the windows are looked at again until the frame is due.
          if self.stopping.is_none() {
            continue;
          }
        } else if !self.handle_waiting() {
          // Heard before a due frame too, or frames longer than their interval would never let a command in.
          break 'running;
        }
      } else {
        match self.receiver.recv_timeout(UndrawnPacer::LOOK) {
          // A stop asked for is taken at once rather than after the next wait.
          Ok(command) => {
            self.handle(command);

            if self.stopping.is_none() {
              continue;
            }
          }
          Err(RecvTimeoutError::Timeout) => {}
          Err(RecvTimeoutError::Disconnected) => break 'running,
        }
      }

      self.forget_gone();

      if self.viewports.is_empty() {
        if !self.retains.is_empty() && self.stopping.is_none() {
          self.ensure_gpu();
          self.keep_retained(Instant::now());

          continue;
        }

        let is_due: bool = self.stopping.is_some() || self.idle_since.is_some_and(|since| since.elapsed() >= IDLE_STOP);

        if is_due && self.try_stop() {
          break 'running;
        }

        continue;
      }

      self.ensure_gpu();

      // A frame drawn that presented nothing waited on no display; wait for a command so the thread does not spin. An
      // undrawn frame's wait is its pacing's.
      if !self.frame() && is_drawing {
        match self.receiver.recv_timeout(UndrawnPacer::LOOK) {
          Ok(command) => self.handle(command),
          Err(RecvTimeoutError::Timeout) => {}
          Err(RecvTimeoutError::Disconnected) => break 'running,
        }
      }
    }

    // Answered once everything the thread made on the GPU is let go: its scenes hold the device as long as the GPU
    // does.
    let reply: Option<Sender<()>> = self.stopping.take();

    drop(self);
    log::info!("Render thread stopped");

    if let Some(reply) = reply {
      let _ = reply.send(());
    }
  }

  /// Handles every command sent by now, answering whether a queue is left to send more.
  fn handle_waiting(&mut self) -> bool {
    loop {
      match self.receiver.try_recv() {
        Ok(command) => self.handle(command),
        Err(TryRecvError::Empty) => return true,
        Err(TryRecvError::Disconnected) => return false,
      }
    }
  }

  /// The frame rate frames are paced by now: the covered rate while every viewport drawn shows nothing of its scene
  /// (`is_picture_covered`); the background limit's while the application is in the background, or while no display
  /// shows any window drawn, each offscreen or drawn hidden, as nobody sees those frames.
  pub(crate) fn get_frame_rate(&self) -> RenderFrameRate {
    if self.is_picture_covered() {
      return self.settings.frame_rate.get_covered();
    }

    let is_unseen: bool = !self.hosts.is_empty()
      && self.hosts.values().all(|host| {
        if host.is_hidden() {
          self.is_drawn_hidden
        } else {
          host.get_surface_target().is_none()
        }
      });

    self.settings.frame_rate.get_applied(self.is_background || is_unseen)
  }

  /// Whether any viewport has somewhere to be drawn now, or captures, which draws into textures of its own whether or
  /// not its window shows anything: a frame is due each turn, rather than a wait.
  pub(crate) fn is_drawing(&self) -> bool {
    self.is_capturing() || self.viewports.values().any(|viewport| self.is_drawn(viewport))
  }

  /// Whether any viewport captures a level map or an object.
  pub(crate) fn is_capturing(&self) -> bool {
    self.viewports.values().any(RenderViewport::is_capturing)
  }

  /// Whether every viewport drawn, one at least, shows nothing of its scene (`is_viewport_covered`): its frames then
  /// draw only what warms beneath and the overlays over it. A capture is never covered.
  fn is_picture_covered(&self) -> bool {
    let drawn: Vec<&RenderViewport> = self
      .viewports
      .values()
      .filter(|viewport| self.is_drawn(viewport))
      .collect();

    !self.is_capturing() && !drawn.is_empty() && drawn.iter().all(|viewport| self.is_viewport_covered(viewport))
  }

  /// Whether `viewport` shows nothing of its scene: the scene its host covers (`LevelScene::is_covered`), as a loading
  /// view does, or its view fades to black whole, as a cover over a jump does.
  fn is_viewport_covered(&self, viewport: &RenderViewport) -> bool {
    let is_scene_covered: bool = viewport
      .get_shown_scene()
      .and_then(|scene| self.scenes.get(&scene))
      .is_some_and(LevelScene::is_covered);

    is_scene_covered || viewport.get_shown_view().is_some_and(SceneView::is_faded_out)
  }

  /// Whether `viewport` is drawn now: its window lays it out somewhere and shows, or is drawn hidden
  /// (`is_drawn_hidden`). A viewport not drawn prepares no view, so none of its cuts settles meanwhile.
  fn is_drawn(&self, viewport: &RenderViewport) -> bool {
    let host: Option<&Arc<dyn RenderWindowHost>> = self.hosts.get(&viewport.get_window());

    host.is_some_and(|host| {
      let (width, height) = host.get_client_size();

      (self.is_drawn_hidden || !host.is_hidden()) && viewport.get_drawn_rect(width, height).is_some()
    })
  }
}
