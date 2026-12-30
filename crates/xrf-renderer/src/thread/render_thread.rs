use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

use xrf_cache::DerivedDataCache;
use xrf_collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use xrf_job::ThreadHeartbeat;
use xrf_renderer_contract::{
  LibraryLocator, RenderFrameRate, RenderRetainId, RenderSceneId, RenderSettings, RenderViewportId, RenderWindowHost,
  RenderWorld,
};
use xrf_renderer_core::GraphReport;
use xrf_streaming::LoadWorkers;

use crate::context::gpu_memory_budget::GpuMemoryBudget;
#[cfg(debug_assertions)]
use crate::frame::jitter_guard::JitterGuard;
use crate::frame::time_slicing::time_slice_budget::TimeSliceBudget;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::frame::timing::frame_clock::FrameClock;
use crate::frame::timing::pacing::frame_pacer::FramePacer;
use crate::frame::timing::pacing::undrawn_pacer::UndrawnPacer;
use crate::scene::streaming_pool::StreamingPool;
use crate::shader::shader_library::ShaderLibrary;
use crate::shader::shader_watcher::ShaderWatcher;
use crate::thread::frame_failure_log::FrameFailureLog;
use crate::thread::frame_threads::FrameThreads;
use crate::thread::gpu::running_gpu::RunningGpu;
use crate::thread::gpu::starting_gpu::StartingGpu;
use crate::thread::loss_backoff::LossBackoff;
use crate::thread::queue::render_command::RenderCommand;
use crate::thread::queue::render_device_state::RenderDeviceState;
use crate::thread::queue::render_hosts::RenderHosts;
use crate::thread::queue::render_link::RenderLink;
use crate::thread::retry_backoff::RetryBackoff;
use crate::thread::views::reopening_scenes::ReopeningScenes;
use crate::view::render_scene::RenderScene;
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
mod render_thread_streaming;
mod render_thread_submit;
mod render_thread_views;

/// Longest sleep between command checks while waiting for the next frame of a limited rate.
///
/// The sleep is high resolution, whereas a channel's timeout rounds up to the system timer's tick of about 16
/// milliseconds.
const PACING_POLL: Duration = Duration::from_millis(1);

/// Time the GPU is kept after the last viewport and retain are gone, so a view shown again soon starts at once.
const IDLE_STOP: Duration = Duration::from_secs(5);

/// Interval between sweeps of the streaming pools.
const POOL_SWEEP: Duration = Duration::from_secs(2);

/// Most released scenes kept in case their levels open again: the one shown last, to which play returns most often.
/// Each holds about a gigabyte.
const RELEASED_SCENES_MOST: usize = 1;

/// Render thread, which owns the GPU and all viewports; all GPU work happens on it.
pub(crate) struct RenderThread {
  receiver: Receiver<RenderCommand>,
  /// State shared with the queue, held weakly: when the last queue is dropped its sender goes too, and the thread stops
  /// as its channel disconnects.
  link: Weak<Mutex<RenderLink>>,
  settings: RenderSettings,
  /// Whether the application is in the background, which applies the background frame rate limit.
  is_background: bool,
  /// Whether viewports of hidden windows are still drawn, into an offscreen image (`RenderCommand::DrawHidden`).
  is_drawn_hidden: bool,
  workers: LoadWorkers,
  /// Placement of this thread and the pool for the frame's parallel work, as `settings.thread_affinity` asks.
  frame_threads: FrameThreads,
  /// Locator of the native libraries the application ships, used when the GPU starts.
  libraries: Arc<dyn LibraryLocator>,
  /// Cache that keeps the driver's compiled pipelines between runs, if any.
  derived_data: Option<Arc<dyn DerivedDataCache>>,
  /// Record of the device in use, kept by the queue across threads.
  device: Arc<RenderDeviceState>,
  /// World to draw, asked for each viewport's frame.
  world: Arc<Mutex<dyn RenderWorld>>,
  shaders: ShaderLibrary,
  /// Shader overrides not applied yet; they take effect at the next frame that is not building passes.
  shader_overrides: Option<BTreeMap<String, String>>,
  /// GPU while its passes build, drawing only window UI overlays; `None` once running.
  starting: Option<StartingGpu>,
  /// Running GPU with its per-frame state.
  running: Option<RunningGpu>,
  /// Last graph description and its time, renewed as often as viewports report.
  graph_report: Option<(Instant, GraphReport)>,
  /// Development check for passes that read the jittered frame after a resolve; compiled out of release builds.
  #[cfg(debug_assertions)]
  jitter_guard: JitterGuard,
  /// Highest GPU allocation seen in any memory report since the GPU started.
  peak_allocated: Option<u64>,
  /// Memory of the GPU at the last pool sweep while it worked, for the report of its loss. A lost one tells nothing.
  memory: Option<GpuMemoryBudget>,
  /// Scheduler of the work that views and scenes draw only every few frames, within a budget set by the frames'
  /// headroom.
  time_slicer: TimeSliceScheduler,
  time_slice_budget: TimeSliceBudget,
  /// Last GPU start failure and its retry time.
  failure: Option<RetryBackoff>,
  loss_backoff: LossBackoff,
  /// Last failure of each window by its key, with its retry time.
  window_failures: HashMap<u64, RetryBackoff>,
  /// Windows that viewports are drawn into, by key.
  hosts: HashMap<u64, Arc<dyn RenderWindowHost>>,
  viewports: BTreeMap<RenderViewportId, RenderViewport>,
  /// Scenes the world streams, shared by the viewports that show them; a scene the world released stays while a
  /// viewport shows it.
  scenes: HashMap<RenderSceneId, RenderScene>,
  /// Scenes shown when the GPU was released, held back until they are complete again.
  reopening: ReopeningScenes,
  /// Retains that keep the GPU started while no viewport draws.
  retains: BTreeSet<RenderRetainId>,
  /// Time the last viewport or retain went; `None` while any is left.
  idle_since: Option<Instant>,
  last_frame: Instant,
  /// Clock of all scenes' frames, which a tool may step; a drawing sequence replaces it with its own times. The next
  /// field is the last frame's draw time on whichever applied.
  clock: FrameClock,
  drawn_at: Instant,
  /// Schedule of frame starts and presents under a frame rate limit.
  pacer: FramePacer,
  /// Frame number for NVIDIA Reflex, strictly increasing over the thread's life, across GPUs.
  latency_frame: u64,
  /// Time each window last called present, from which frame intervals are measured.
  last_present: HashMap<u64, Instant>,
  /// Watcher that triggers a shader reload in debug builds when a shader file is written.
  shader_watcher: ShaderWatcher,
  /// Time of the last streaming pool sweep.
  pools_swept: Instant,
  /// Whether a scene was released or dropped since, so the pools are swept without waiting.
  is_sweep_due: bool,
  /// Pool that limits the textures no scene samples any more.
  texture_pool: StreamingPool,
  /// Pool that limits the scenes the world released, by their sectors' bytes.
  geometry_pool: StreamingPool,
  /// Released scenes evicted by the last sweep, reported to the world with the next frame's feedback.
  evicted_scenes: HashSet<RenderSceneId>,
  /// Sender to answer once a requested stop is complete.
  stopping: Option<Sender<()>>,
  /// Failures that repeat every frame (frame, grid, composition), logged only when they change.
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
      memory: None,
      time_slicer: TimeSliceScheduler::new(),
      time_slice_budget: TimeSliceBudget::default(),
      failure: None,
      loss_backoff: LossBackoff::default(),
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
      is_sweep_due: false,
      texture_pool: StreamingPool::new("textures"),
      geometry_pool: StreamingPool::new("level sectors"),
      evicted_scenes: HashSet::new(),
      stopping: None,
      frame_failures: FrameFailureLog::default(),
    }
  }

  /// Runs until stopped or idle for `IDLE_STOP`.
  ///
  /// It draws paced frames while any viewport draws, runs undrawn ones while none does (`UndrawnPacer`), and handles
  /// commands in between.
  pub(crate) fn run(mut self) {
    log::info!("Render thread started");
    self.frame_threads.apply(self.settings.thread_affinity);

    let heartbeat: ThreadHeartbeat = ThreadHeartbeat::start("xrf-render");

    'running: loop {
      heartbeat.beat();

      let is_drawing: bool = self.is_drawing();

      if is_drawing {
        // Under a rate limit, handle commands until the next frame should start.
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

          // A sleep is precise enough here: the lead's margin covers a late wake.
          std::thread::sleep(left.min(PACING_POLL));
        }
      } else if !self.viewports.is_empty() {
        // Viewports that draw nothing still run undrawn frames at the current rate; commands handled meanwhile do not
        // delay them.
        let interval: Option<Duration> = self.get_frame_rate().get_interval();

        if let Some(wait) = UndrawnPacer::get_wait(self.last_frame, interval, Instant::now()) {
          match self.receiver.recv_timeout(wait) {
            Ok(command) => self.handle(command),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break 'running,
          }

          // A requested stop skips the wait; otherwise the windows are checked again until the frame is due.
          if self.stopping.is_none() {
            continue;
          }
        } else if !self.handle_waiting() {
          // Commands are also handled before a due frame, or frames longer than their interval would never let one in.
          break 'running;
        }
      } else {
        match self.receiver.recv_timeout(UndrawnPacer::LOOK) {
          // A requested stop is handled at once rather than after the next wait.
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

      // A drawn frame that presented nothing waited for no display, so wait for a command rather than spin. An undrawn
      // frame is already paced.
      if !self.frame() && is_drawing {
        match self.receiver.recv_timeout(UndrawnPacer::LOOK) {
          Ok(command) => self.handle(command),
          Err(RecvTimeoutError::Timeout) => {}
          Err(RecvTimeoutError::Disconnected) => break 'running,
        }
      }
    }

    // Answered only after everything on the GPU is released, since the scenes hold the device too.
    let reply: Option<Sender<()>> = self.stopping.take();

    drop(self);
    log::info!("Render thread stopped");

    if let Some(reply) = reply {
      let _ = reply.send(());
    }
  }

  /// Handles every command sent so far and returns whether a queue is left to send more.
  fn handle_waiting(&mut self) -> bool {
    loop {
      match self.receiver.try_recv() {
        Ok(command) => self.handle(command),
        Err(TryRecvError::Empty) => return true,
        Err(TryRecvError::Disconnected) => return false,
      }
    }
  }

  /// Returns the frame rate to apply now.
  ///
  /// It is the covered rate while no drawn viewport shows any of its scene (`is_picture_covered`), and the background
  /// limit while the application is in the background or no drawn window is on a display.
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

  /// Returns whether any viewport is drawn now or captures. A capture draws into its own textures, whatever its window
  /// shows.
  pub(crate) fn is_drawing(&self) -> bool {
    self.is_capturing() || self.viewports.values().any(|viewport| self.is_drawn(viewport))
  }

  /// Returns whether any viewport captures a level map or an object.
  pub(crate) fn is_capturing(&self) -> bool {
    self.viewports.values().any(RenderViewport::is_capturing)
  }

  /// Returns whether at least one viewport is drawn and none of them shows any of its scene (`is_viewport_covered`).
  ///
  /// A capture is never covered.
  fn is_picture_covered(&self) -> bool {
    let drawn: Vec<&RenderViewport> = self
      .viewports
      .values()
      .filter(|viewport| self.is_drawn(viewport))
      .collect();

    !self.is_capturing() && !drawn.is_empty() && drawn.iter().all(|viewport| self.is_viewport_covered(viewport))
  }

  /// Returns whether `viewport` shows nothing of its scene, because its host covers it (`LevelScene::is_covered`), as a
  /// loading view does, or its view has faded fully to black.
  fn is_viewport_covered(&self, viewport: &RenderViewport) -> bool {
    let is_scene_covered: bool = viewport
      .get_shown_scene()
      .and_then(|scene| self.scenes.get(&scene))
      .is_some_and(|scene| scene.level.is_covered());

    is_scene_covered || viewport.get_shown_view().is_some_and(SceneView::is_faded_out)
  }

  /// Returns whether `viewport` is drawn now: laid out in a window that is visible or drawn hidden (`is_drawn_hidden`).
  ///
  /// A viewport that is not drawn prepares no view, so none of its camera cuts settles meanwhile.
  fn is_drawn(&self, viewport: &RenderViewport) -> bool {
    let host: Option<&Arc<dyn RenderWindowHost>> = self.hosts.get(&viewport.get_window());

    host.is_some_and(|host| {
      let (width, height) = host.get_client_size();

      (self.is_drawn_hidden || !host.is_hidden()) && viewport.get_drawn_rect(width, height).is_some()
    })
  }
}
