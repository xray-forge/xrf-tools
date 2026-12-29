use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::task::Waker;
use std::time::Duration;

use xrf_cache::{AppCache, DerivedDataCache};
use xrf_collections::BTreeMap;
use xrf_directories::InstallLayout;
use xrf_error::XrfResult;
use xrf_game_overlay::{OverlayFrame, OverlayViewClick};
use xrf_game_platform::{PlatformSize, PlatformWindow};
use xrf_game_settings::GameSettings;
use xrf_icon_renderer::IconRenderer;
use xrf_level_presentation::LevelObjectKind;
use xrf_renderer::{RenderCommand, RenderQueue, RenderWait};
use xrf_renderer_contract::{
  RenderCaptureCopy, RenderDebugView, RenderDeviceReport, RenderDeviceSink, RenderFrameReport, RenderHelperOptions,
  RenderLoadReport, RenderMemoryDetail, RenderMemoryReport, RenderOverlay, RenderPick, RenderRect, RenderSceneId,
  RenderScreenshot, RenderSelection, RenderSettleReport, RenderViewOptions, RenderViewportId, RenderViewportLayout,
  RenderWindowHost, RenderWorld,
};
use xrf_renderer_host::{RENDERER_CACHE_CLIENT, RendererLibraries};
use xrf_streaming::{LoadWorkers, StreamingPriority};
use xrf_world::{
  World, WorldLevelSource, WorldMusicCommand, WorldObjectLight, WorldObjectModel, WorldObjectProvider,
  WorldOneShotSounds, WorldSceneSound, WorldViewProvider, WorldWeatherPlay, WorldWeatherReport, WorldWeatherTransition,
};

use crate::render::game_draw_view::GameDrawView;
use crate::render::game_frame_times::GameFrameTimes;
use crate::render::game_hitch_counts::GameHitchCounts;
use crate::render::game_hitch_log::GameHitchLog;
use crate::render::game_icon_drawer::GameIconDrawer;
use crate::render::game_memory_view::GameMemoryView;
use crate::render::game_pick_view::GamePickView;
use crate::render::game_render_sink::GameRenderSink;
use crate::render::game_world_sink::GameWorldSink;
use crate::sound::game_sound_view::GameSoundView;
use crate::visual::game_empty_object_provider::GameEmptyObjectProvider;
use crate::weather::game_weather_view::GameWeatherView;

/// The game's one view of the world: the render queue, the drawn world and the viewport that fills the window.
pub struct GameView {
  queue: RenderQueue,
  world: Arc<Mutex<World>>,
  /// Scene of the shown level, or [`GameRenderSink::NO_SCENE`]; only its load reports count.
  scene: Arc<AtomicU64>,
  /// Whether the renderer reported the shown level ready.
  ready: Arc<AtomicBool>,
  /// Last reported load progress of the shown level.
  load: Arc<Mutex<Option<RenderLoadReport>>>,
  /// Last reported cut the view drew whole.
  settle: Arc<Mutex<RenderSettleReport>>,
  /// Number of view frames drawn.
  drawn: Arc<AtomicU64>,
  /// Latest frame report, shared with its readers.
  frame: Arc<Mutex<Option<Arc<RenderFrameReport>>>>,
  /// Recent frame times.
  frame_times: Arc<Mutex<GameFrameTimes>>,
  /// Slow frames of play, counted and logged.
  hitch_log: Arc<Mutex<GameHitchLog>>,
  /// Whether a UI overlay was ever sent.
  has_ui_overlay: AtomicBool,
  /// Last weather report of the view.
  weather: Arc<Mutex<Option<WorldWeatherReport>>>,
  /// Whether the level's volumes are drawn, kept across settings changes.
  is_volumes_shown: AtomicBool,
  /// Debug view shown in place of the normal picture, kept across settings changes.
  debug_view: Mutex<RenderDebugView>,
  /// Whether the window is drawn while hidden (`draw_hidden`).
  is_drawn_hidden: AtomicBool,
  /// Whether a loading view covers the level, as the world last received it (`set_covered`).
  is_covered: AtomicBool,
  /// Drawer of items' pictures, created at the first request.
  icon_drawer: OnceLock<Arc<GameIconDrawer>>,
  /// Cache of those pictures between runs, if any.
  icon_store: Option<Arc<dyn DerivedDataCache>>,
}

impl GameView {
  /// Viewport that fills the game window.
  pub(crate) const VIEWPORT: RenderViewportId = RenderViewportId(1);

  /// Offscreen viewport items' pictures are drawn in.
  const ICON_VIEWPORT: RenderViewportId = RenderViewportId(2);

  /// Kinds of level objects whose helpers are volumes, as `RenderHelperOptions::kinds` bits.
  const VOLUME_KINDS: [LevelObjectKind; 4] = [
    LevelObjectKind::SmartTerrains,
    LevelObjectKind::Restrictors,
    LevelObjectKind::Anomalies,
    LevelObjectKind::LevelChangers,
  ];

  /// Longest wait for each step of stopping the render thread.
  const STOP_WAIT: Duration = Duration::from_secs(5);

  /// Starts the renderer and the world on `workers` with `settings`; the renderer stores its caches in `cache`, and
  /// tells `device_sink` of its GPU.
  pub fn start(
    workers: LoadWorkers,
    settings: &GameSettings,
    cache: Option<&AppCache>,
    device_sink: Arc<dyn RenderDeviceSink>,
  ) -> Self {
    let world: Arc<Mutex<World>> = Arc::new(Mutex::new(World::new(workers.clone())));
    let mut queue: RenderQueue = RenderQueue::new(
      workers,
      Arc::new(RendererLibraries::new(InstallLayout::locate_executable())),
      Arc::clone(&world) as Arc<Mutex<dyn RenderWorld>>,
    )
    .with_device_sink(device_sink);

    if let Some(cache) = cache {
      queue = queue.with_derived_data_cache(cache.open_derived_data(RENDERER_CACHE_CLIENT));
    }

    queue.send(RenderCommand::Settings {
      settings: settings.get_render_settings(),
    });

    Self {
      queue,
      world,
      scene: Arc::new(AtomicU64::new(GameRenderSink::NO_SCENE)),
      ready: Arc::new(AtomicBool::new(false)),
      load: Arc::new(Mutex::new(None)),
      settle: Arc::new(Mutex::new(RenderSettleReport::default())),
      drawn: Arc::new(AtomicU64::new(0)),
      frame: Arc::new(Mutex::new(None)),
      frame_times: Arc::new(Mutex::new(GameFrameTimes::default())),
      hitch_log: Arc::new(Mutex::new(GameHitchLog::default())),
      has_ui_overlay: AtomicBool::new(false),
      weather: Arc::new(Mutex::new(None)),
      is_volumes_shown: AtomicBool::new(false),
      debug_view: Mutex::new(RenderDebugView::Final),
      is_drawn_hidden: AtomicBool::new(false),
      is_covered: AtomicBool::new(false),
      icon_drawer: OnceLock::new(),
      icon_store: cache.map(|cache| cache.open_derived_data(GameIconDrawer::STORE)),
    }
  }

  /// Returns whether a UI overlay was sent, which every later frame draws.
  pub(crate) fn has_ui_overlay(&self) -> bool {
    self.has_ui_overlay.load(Ordering::Acquire)
  }

  /// Returns the number of view frames drawn so far.
  pub fn count_drawn(&self) -> u64 {
    self.drawn.load(Ordering::Acquire)
  }

  /// Returns the load progress of the shown level, or `None` before its first report.
  pub(crate) fn get_load(&self) -> Option<RenderLoadReport> {
    *self.load.lock().unwrap_or_else(PoisonError::into_inner)
  }

  /// Returns the latest numbered cut (`GameDrawnCamera::cut`) the shown level drew whole while ready.
  pub(crate) fn get_settle(&self) -> RenderSettleReport {
    *self.settle.lock().unwrap_or_else(PoisonError::into_inner)
  }

  /// Returns the latest frame report, shared with other readers, or `None` before the first.
  pub fn get_frame_report(&self) -> Option<Arc<RenderFrameReport>> {
    self.frame.lock().unwrap_or_else(PoisonError::into_inner).clone()
  }

  /// Returns the GPU the view is drawn on with its capabilities, or `None` before one is started.
  pub fn get_device(&self) -> Option<RenderDeviceReport> {
    self.queue.describe_device()
  }

  /// Returns the recent frame times, which the render thread locks once per report.
  pub fn get_frame_times(&self) -> &Mutex<GameFrameTimes> {
    &self.frame_times
  }

  /// Returns the number of slow frames since the start, by cause.
  pub fn count_hitches(&self) -> GameHitchCounts {
    self.lock_hitch_log().get_counts()
  }

  /// Logs slow frames with their cause from now on.
  pub fn log_hitches(&self) {
    self.lock_hitch_log().enable();
  }

  /// Returns whether the shown level is ready, with every sector, particle and texture settled.
  pub fn is_ready(&self) -> bool {
    self.ready.load(Ordering::Acquire)
  }

  /// Attaches the view to `window` through `host` with `settings`.
  ///
  /// `waker` wakes the main thread for events a load or a cover waits for.
  pub fn attach(
    &self,
    host: Arc<dyn RenderWindowHost>,
    window: &PlatformWindow,
    settings: &GameSettings,
    waker: Waker,
  ) {
    self.queue.send(RenderCommand::Attach {
      id: Self::VIEWPORT,
      host,
      sink: Box::new(GameRenderSink {
        scene: Arc::clone(&self.scene),
        ready: Arc::clone(&self.ready),
        load: Arc::clone(&self.load),
        settle: Arc::clone(&self.settle),
        drawn: Arc::clone(&self.drawn),
        frame: Arc::clone(&self.frame),
        frame_times: Arc::clone(&self.frame_times),
        hitch_log: Arc::clone(&self.hitch_log),
        waker,
      }),
    });
    self.lock_world().attach(
      Self::VIEWPORT,
      Box::new(GameWorldSink {
        weather: Arc::clone(&self.weather),
      }),
    );
    // The game's level is always the one heard, never an item's picture scene.
    self.lock_world().set_listener(Self::VIEWPORT);
    self.lock_world().set_settings(settings.world.clone());
    self.send_options(settings);
    self.fit(window);
  }

  /// Returns the drawer of items' pictures, created at the first call.
  ///
  /// Call it on the main thread, which also stops the renderer, so none is created after that.
  pub(crate) fn get_icon_drawer(&self) -> &Arc<GameIconDrawer> {
    self.icon_drawer.get_or_init(|| {
      Arc::new(GameIconDrawer::new(
        IconRenderer::attach(self.queue.clone(), Arc::clone(&self.world), Self::ICON_VIEWPORT),
        self.icon_store.clone(),
      ))
    })
  }

  /// Applies `settings` to the view and the world from the next frame. Window settings apply only when the window
  /// opens.
  pub(crate) fn apply_settings(&self, settings: &GameSettings) {
    self.queue.send(RenderCommand::Settings {
      settings: settings.get_render_settings(),
    });
    self.lock_world().set_settings(settings.world.clone());
    self.send_options(settings);
  }

  /// Draws the window's frames also while it is hidden, from the next frame.
  ///
  /// They are not presented, and the background limit paces them (`RenderCommand::DrawHidden`).
  pub fn draw_hidden(&self) {
    self.is_drawn_hidden.store(true, Ordering::Release);
    self.queue.send(RenderCommand::DrawHidden { is_drawn: true });
  }

  /// Returns whether the window is drawn while hidden (`draw_hidden`).
  pub fn is_drawn_hidden(&self) -> bool {
    self.is_drawn_hidden.load(Ordering::Acquire)
  }

  /// Sets whether a loading view covers the level, which then streams in at a load's pace (`World::set_covered`).
  ///
  /// Only a change reaches the world, since the render thread holds its lock for whole frames.
  pub(crate) fn set_covered(&self, is_covered: bool) {
    if self.is_covered.swap(is_covered, Ordering::AcqRel) != is_covered {
      self.lock_world().set_covered(Self::VIEWPORT, is_covered);
    }
  }

  /// Applies the background frame limit from the next frame while `is_background`, or the normal one otherwise.
  pub(crate) fn set_background(&self, is_background: bool) {
    self.lock_hitch_log().set_background(is_background);
    self.queue.send(RenderCommand::Background { is_background });
  }

  /// Sends the view features and upscaling of `settings`, with the volumes and debug view of the developer tools.
  fn send_options(&self, settings: &GameSettings) {
    let mut options: RenderViewOptions = settings.get_view_options();

    options.mode.debug_view = *self.debug_view.lock().unwrap_or_else(PoisonError::into_inner);

    if self.is_volumes_shown.load(Ordering::Acquire) {
      options.helpers = RenderHelperOptions {
        is_shown: true,
        kinds: Self::VOLUME_KINDS
          .into_iter()
          .fold(0, |kinds, kind| kinds | (1 << kind as u32)),
        ..RenderHelperOptions::default()
      };
    }

    self.queue.send(RenderCommand::Options {
      id: Self::VIEWPORT,
      options: Box::new(options),
    });
  }

  /// Fits the view to the drawable size and pixel density of `window`.
  pub(crate) fn fit(&self, window: &PlatformWindow) {
    let PlatformSize { width, height } = window.get_size();

    self.queue.send(RenderCommand::Layout {
      id: Self::VIEWPORT,
      layout: RenderViewportLayout {
        rect: RenderRect {
          x: 0,
          y: 0,
          width,
          height,
        },
        scale: window.get_scale(),
        ..RenderViewportLayout::default()
      },
    });
  }

  /// Replaces the renderer's embedded shaders by the `modules` of the same names, from the next frame that builds no
  /// passes.
  ///
  /// A module that fails is logged and drawn from its embedded source.
  pub(crate) fn override_shaders(&self, modules: BTreeMap<String, String>) {
    self.queue.send(RenderCommand::ShaderOverrides { modules });
  }

  /// Requests a copy of the next finished window frame; none comes while the window draws nothing.
  pub fn capture(&self) -> Receiver<XrfResult<RenderCaptureCopy>> {
    let (reply, answer) = mpsc::channel();

    self.queue.send(RenderCommand::Capture {
      id: Self::VIEWPORT,
      reply,
    });

    answer
  }

  /// Requests a screenshot of the next view frame: the world or debug view, without overlays, outlines, helpers or UI.
  ///
  /// None comes while the view draws no scene. The renderer answers with the reason when it cannot make one.
  pub fn screenshot(&self) -> Receiver<XrfResult<RenderCaptureCopy>> {
    Self::request_screenshot(&self.queue)
  }

  /// Returns a function that requests a [`Self::screenshot`] later from another thread.
  pub(crate) fn share_screenshot(&self) -> impl FnOnce() -> Receiver<XrfResult<RenderCaptureCopy>> + Send + 'static {
    let queue: RenderQueue = self.queue.clone();

    move || Self::request_screenshot(&queue)
  }

  /// Requests a screenshot of the view's next frame from `queue`.
  fn request_screenshot(queue: &RenderQueue) -> Receiver<XrfResult<RenderCaptureCopy>> {
    // todo: keep the HUD layer in a clean shot once the game draws one: the renderer's screenshot draws no UI overlay,
    //  and the view takes one UI overlay a viewport, which the overlay holds.
    let (reply, answer) = mpsc::channel();

    queue.send(RenderCommand::Screenshot {
      id: Self::VIEWPORT,
      screenshot: RenderScreenshot::default(),
      reply,
    });

    answer
  }

  /// Draws the UI overlay `frame` over the view from the next frame, applying its texture changes first.
  pub(crate) fn draw_ui_overlay(&self, frame: OverlayFrame) {
    let OverlayFrame { textures, ui_overlay } = frame;

    if !textures.set.is_empty() || !textures.free.is_empty() {
      self.queue.send(RenderCommand::UiOverlayTextures {
        id: Self::VIEWPORT,
        textures,
      });
    }

    self.queue.send(RenderCommand::UiOverlay {
      id: Self::VIEWPORT,
      ui_overlay,
    });
    self.has_ui_overlay.store(true, Ordering::Release);
  }

  /// Shows `level` with the camera and time of day of `view` and the objects of `objects`, in place of the level's
  /// spawn.
  ///
  /// It returns the target of one-off sounds, or `None` when the view was detached. One lock covers the change, so no
  /// frame shows the level without its providers.
  pub(crate) fn show(
    &self,
    level: Arc<dyn WorldLevelSource>,
    view: Arc<dyn WorldViewProvider>,
    objects: Arc<dyn WorldObjectProvider>,
  ) -> Option<WorldOneShotSounds> {
    let mut world: MutexGuard<'_, World> = self.lock_world();
    let scene: Option<RenderSceneId> = world.show_level(Self::VIEWPORT, Some(level));

    // The render thread cannot report the scene before this, since it needs the world lock held here.
    self.scene.store(
      scene.map_or(GameRenderSink::NO_SCENE, |scene| u64::from(scene.0)),
      Ordering::Release,
    );
    world.set_view_provider(Self::VIEWPORT, view);
    world.set_object_provider(Self::VIEWPORT, objects);
    world.set_covered(Self::VIEWPORT, self.is_covered.load(Ordering::Acquire));
    world.open_one_shot_sounds(Self::VIEWPORT)
  }

  /// Returns the scene of the shown level, or `None` while none shows.
  pub(crate) fn get_scene(&self) -> Option<RenderSceneId> {
    let scene: u64 = self.scene.load(Ordering::Acquire);

    (scene != GameRenderSink::NO_SCENE).then_some(RenderSceneId(scene as u32))
  }

  /// Loads `level` beside the shown one and returns its scene, which stays loaded until [`Self::unload_level`].
  ///
  /// It has no sounds and no objects, since the simulation has not entered it.
  pub(crate) fn load_level(&self, level: Arc<dyn WorldLevelSource>) -> RenderSceneId {
    self
      .lock_world()
      .load_level(level, Some(Arc::new(GameEmptyObjectProvider)))
  }

  /// Reads `models` into the loaded scene `scene` ahead of the objects that will use them (`World::preload_models`).
  pub(crate) fn preload_models(&self, scene: RenderSceneId, models: &[WorldObjectModel]) {
    self.lock_world().preload_models(scene, models);
  }

  /// Reads `lights` into the loaded scene `scene` ahead of the objects that give them (`World::preload_lights`).
  pub(crate) fn preload_lights(&self, scene: RenderSceneId, lights: &[WorldObjectLight]) {
    self.lock_world().preload_lights(scene, lights);
  }

  /// Sets the streaming `priority` of the loaded scene `scene` while no viewport shows it.
  pub(crate) fn set_level_priority(&self, scene: RenderSceneId, priority: StreamingPriority) {
    self.lock_world().set_level_priority(scene, priority);
  }

  /// Requests the load progress of `scene`, answered on the render thread's next frame.
  pub(crate) fn describe_scene_load(&self, scene: RenderSceneId) -> Receiver<Option<RenderLoadReport>> {
    let (reply, answer) = mpsc::channel();

    self.queue.send(RenderCommand::DescribeSceneLoad { id: scene, reply });

    answer
  }

  /// Releases the loaded scene `scene`, which the world drops unless it is shown.
  pub(crate) fn unload_level(&self, scene: RenderSceneId) {
    self.lock_world().unload_level(scene);
  }

  /// Hides the shown level, releasing its scene and providers and forgetting its load, readiness and cut.
  ///
  /// The next level then loads afresh, and the world holds nothing of a stopped game.
  pub(crate) fn hide(&self) {
    let mut world: MutexGuard<'_, World> = self.lock_world();

    world.show_level(Self::VIEWPORT, None);
    world.release_view_provider(Self::VIEWPORT);
    self.scene.store(GameRenderSink::NO_SCENE, Ordering::Release);
    self.ready.store(false, Ordering::Release);
    *self.load.lock().unwrap_or_else(PoisonError::into_inner) = None;
    *self.settle.lock().unwrap_or_else(PoisonError::into_inner) = RenderSettleReport::default();
  }

  /// Detaches the view and stops the renderer, in the order the window needs: detach, wait for it, then stop the
  /// thread.
  ///
  /// The window may be dropped afterwards.
  pub fn stop(self) {
    self.queue.send(RenderCommand::Detach { id: Self::VIEWPORT });
    self.lock_world().detach(Self::VIEWPORT);

    let handled: RenderWait = self.queue.wait_handled(Self::STOP_WAIT);
    let stopped: RenderWait = self.queue.stop(Self::STOP_WAIT);

    log::info!("Renderer stopped: detach {handled:?}, thread {stopped:?}");
  }

  /// Locks the world, which the render thread holds for a whole frame.
  ///
  /// Hold it only to store a request, so the main thread waits at most one frame.
  fn lock_world(&self) -> MutexGuard<'_, World> {
    self.world.lock().unwrap_or_else(PoisonError::into_inner)
  }

  fn lock_hitch_log(&self) -> MutexGuard<'_, GameHitchLog> {
    self.hitch_log.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

impl GameMemoryView for GameView {
  fn describe_memory(&self) -> Receiver<Option<RenderMemoryReport>> {
    let (reply, answer) = mpsc::channel();

    self.queue.send(RenderCommand::DescribeMemory {
      detail: RenderMemoryDetail::Sections,
      reply,
    });

    answer
  }
}

impl GamePickView for GameView {
  /// Skips glass and other composited surfaces, so the object behind a window is picked.
  fn pick(&self, at: OverlayViewClick) -> Receiver<XrfResult<RenderPick>> {
    let (reply, answer) = mpsc::channel();

    self.queue.send(RenderCommand::Pick {
      id: Self::VIEWPORT,
      x: at.x,
      y: at.y,
      is_through: true,
      reply,
    });

    answer
  }
}

impl GameDrawView for GameView {
  fn select(&self, selection: Option<RenderSelection>) {
    self.queue.send(RenderCommand::Selection {
      id: Self::VIEWPORT,
      selection,
    });
  }

  /// Draws at once, with any shown scene.
  fn draw(&self, overlays: Vec<RenderOverlay>) {
    self.queue.send(RenderCommand::Overlays {
      id: Self::VIEWPORT,
      overlays,
      scene: None,
    });
  }

  /// Shows the level's helpers of the volume kinds, which the view otherwise hides.
  fn show_volumes(&self, is_shown: bool, settings: &GameSettings) {
    self.is_volumes_shown.store(is_shown, Ordering::Release);
    self.send_options(settings);
  }

  /// Uses the renderer's debug view over level data already on the GPU.
  fn show_debug_view(&self, view: RenderDebugView, settings: &GameSettings) {
    *self.debug_view.lock().unwrap_or_else(PoisonError::into_inner) = view;
    self.send_options(settings);
  }

  fn lose_gpu(&self) {
    self.queue.send(RenderCommand::LoseGpu);
  }
}

impl GameSoundView for GameView {
  /// Copies the scene's sound under one short lock, in a few dozen microseconds at a walking pose.
  fn report_sound(&self) -> Option<WorldSceneSound> {
    self.lock_world().report_sound(Self::VIEWPORT)
  }

  /// Passes the command to the world under one short lock; the track plays from the next frame of level sound.
  fn play_music(&self, command: &WorldMusicCommand) -> bool {
    self.lock_world().command_music(Self::VIEWPORT, command)
  }
}

impl GameWeatherView for GameView {
  /// Passes the request to the world under one short lock; the world reads the cycle on its workers, then plays it.
  fn play_weather(&self, play: WorldWeatherPlay, transition: WorldWeatherTransition) {
    self.lock_world().play_weather(Self::VIEWPORT, play, transition);
  }

  fn play_weather_effect(&self, name: Option<&str>) {
    self.lock_world().play_weather_effect(Self::VIEWPORT, name);
  }

  /// Reads the sink's copy and never locks the world.
  fn get_weather_report(&self) -> Option<WorldWeatherReport> {
    self.weather.lock().unwrap_or_else(PoisonError::into_inner).clone()
  }
}
