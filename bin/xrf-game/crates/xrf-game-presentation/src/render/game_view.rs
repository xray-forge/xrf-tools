use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::task::Waker;
use std::time::Duration;

use xrf_cache::{AppCache, DerivedDataCache};
use xrf_directories::InstallLayout;
use xrf_error::XrfResult;
use xrf_game_overlay::{OverlayFrame, OverlayViewClick};
use xrf_game_platform::{PlatformSize, PlatformWindow};
use xrf_game_settings::GameSettings;
use xrf_icon_renderer::IconRenderer;
use xrf_level_presentation::LevelObjectKind;
use xrf_renderer::{RenderCommand, RenderQueue, RenderWait};
use xrf_renderer_contract::{
  RenderCaptureCopy, RenderDebugView, RenderDeviceReport, RenderFrameReport, RenderHelperOptions, RenderLoadReport,
  RenderMemoryDetail, RenderMemoryReport, RenderOverlay, RenderPick, RenderRect, RenderSceneId, RenderScreenshot,
  RenderSelection, RenderSettleReport, RenderViewOptions, RenderViewportId, RenderViewportLayout, RenderWindowHost,
  RenderWorld,
};
use xrf_renderer_host::{RENDERER_CACHE_CLIENT, RendererLibraries};
use xrf_streaming::{LoadWorkers, StreamingPriority};
use xrf_world::{
  World, WorldLevelSource, WorldMusicCommand, WorldObjectModel, WorldObjectProvider, WorldOneShotSounds,
  WorldSceneSound, WorldViewProvider, WorldWeatherPlay, WorldWeatherReport, WorldWeatherTransition,
};

use crate::render::game_draw_view::GameDrawView;
use crate::render::game_frame_times::GameFrameTimes;
use crate::render::game_icon_drawer::GameIconDrawer;
use crate::render::game_memory_view::GameMemoryView;
use crate::render::game_pick_view::GamePickView;
use crate::render::game_render_sink::GameRenderSink;
use crate::render::game_world_sink::GameWorldSink;
use crate::sound::game_sound_view::GameSoundView;
use crate::visual::game_empty_object_provider::GameEmptyObjectProvider;
use crate::weather::game_weather_view::GameWeatherView;

/// Single game view of the world: render queue, drawn world and the viewport filling the window.
pub struct GameView {
  queue: RenderQueue,
  world: Arc<Mutex<World>>,
  /// Scene of the shown level, as showing it answered; [`GameRenderSink::NO_SCENE`] while none is shown. Only its load
  /// reports count, so a level hidden reports nothing more.
  scene: Arc<AtomicU64>,
  /// Scene of the level preloaded, which the world keeps loaded beside the level shown; `None` with none.
  preloaded: Mutex<Option<RenderSceneId>>,
  /// Whether the shown level became ready, as the renderer reported.
  ready: Arc<AtomicBool>,
  /// Load progress of the shown level, as last reported.
  load: Arc<Mutex<Option<RenderLoadReport>>>,
  /// The latest numbered cut the view drew whole, as last reported.
  settle: Arc<Mutex<RenderSettleReport>>,
  /// Count of view frames drawn.
  drawn: Arc<AtomicU64>,
  /// Latest frame report, shared with every reader until replaced.
  frame: Arc<Mutex<Option<Arc<RenderFrameReport>>>>,
  /// Recent frame times from the reports.
  frame_times: Arc<Mutex<GameFrameTimes>>,
  /// Whether a UI overlay was sent to draw over the view yet.
  has_ui_overlay: AtomicBool,
  /// Last weather report of the view, kept by its sink.
  weather: Arc<Mutex<Option<WorldWeatherReport>>>,
  /// Whether level volumes are drawn, switched by the developer tools and kept across settings updates.
  is_volumes_shown: AtomicBool,
  /// Debug view shown instead of the finished frame, kept across settings updates.
  debug_view: Mutex<RenderDebugView>,
  /// Whether the window is drawn while hidden (`draw_hidden`).
  is_drawn_hidden: AtomicBool,
  /// Whether a loading view covers the level (`set_covered`), as the world was last told.
  is_covered: AtomicBool,
  /// Draws items' pictures beside the view, made as first asked for.
  icon_drawer: OnceLock<Arc<GameIconDrawer>>,
  /// Where those pictures are kept between runs; `None` without a cache.
  icon_store: Option<Arc<dyn DerivedDataCache>>,
}

impl GameView {
  /// Viewport that fills the game window.
  pub(crate) const VIEWPORT: RenderViewportId = RenderViewportId(1);

  /// Viewport items' pictures are drawn in, in no window.
  const ICON_VIEWPORT: RenderViewportId = RenderViewportId(2);

  /// Level object kinds whose helpers are level volumes, as `RenderHelperOptions::kinds` bits.
  const VOLUME_KINDS: [LevelObjectKind; 4] = [
    LevelObjectKind::SmartTerrains,
    LevelObjectKind::Restrictors,
    LevelObjectKind::Anomalies,
    LevelObjectKind::LevelChangers,
  ];

  /// Wait per attempt for the render thread when stopping.
  const STOP_WAIT: Duration = Duration::from_secs(5);

  /// Starts the renderer and world on `workers` with `settings`, the renderer keeping what it learns in `cache`.
  pub fn start(workers: LoadWorkers, settings: &GameSettings, cache: Option<&AppCache>) -> Self {
    let world: Arc<Mutex<World>> = Arc::new(Mutex::new(World::new(workers.clone())));
    let mut queue: RenderQueue = RenderQueue::new(
      workers,
      Arc::new(RendererLibraries::new(InstallLayout::locate_executable())),
      Arc::clone(&world) as Arc<Mutex<dyn RenderWorld>>,
    );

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
      preloaded: Mutex::new(None),
      ready: Arc::new(AtomicBool::new(false)),
      load: Arc::new(Mutex::new(None)),
      settle: Arc::new(Mutex::new(RenderSettleReport::default())),
      drawn: Arc::new(AtomicU64::new(0)),
      frame: Arc::new(Mutex::new(None)),
      frame_times: Arc::new(Mutex::new(GameFrameTimes::default())),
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

  /// Returns whether a UI overlay was sent to draw over the view, covering frames from then on.
  pub(crate) fn has_ui_overlay(&self) -> bool {
    self.has_ui_overlay.load(Ordering::Acquire)
  }

  /// Returns the count of view frames drawn so far.
  pub fn count_drawn(&self) -> u64 {
    self.drawn.load(Ordering::Acquire)
  }

  /// Returns the shown level load progress; `None` before the first report.
  pub(crate) fn get_load(&self) -> Option<RenderLoadReport> {
    *self.load.lock().unwrap_or_else(PoisonError::into_inner)
  }

  /// Returns the latest cut the drawn view numbered (`GameDrawnCamera::cut`) that the shown level drew whole while
  /// ready, as last reported; none settled before its first report.
  pub(crate) fn get_settle(&self) -> RenderSettleReport {
    *self.settle.lock().unwrap_or_else(PoisonError::into_inner)
  }

  /// Returns the latest frame report, shared by every reader until the next; `None` before the first.
  pub fn get_frame_report(&self) -> Option<Arc<RenderFrameReport>> {
    self.frame.lock().unwrap_or_else(PoisonError::into_inner).clone()
  }

  /// Returns the GPU the view is drawn on and what it can do; `None` while no GPU is started.
  pub fn get_device(&self) -> Option<RenderDeviceReport> {
    self.queue.describe_device()
  }

  /// Returns the recent frame times, locked once per report by the render thread.
  pub fn get_frame_times(&self) -> &Mutex<GameFrameTimes> {
    &self.frame_times
  }

  /// Returns whether the shown level is ready, with every sector, particle and texture settled.
  pub fn is_ready(&self) -> bool {
    self.ready.load(Ordering::Acquire)
  }

  /// Attaches the view to `window` through `host`, with features and upscaling from `settings`. `waker` wakes the main
  /// thread when the level first becomes ready.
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
        waker,
      }),
    });
    self.lock_world().attach(
      Self::VIEWPORT,
      Box::new(GameWorldSink {
        weather: Arc::clone(&self.weather),
      }),
    );
    // Its level is the one heard, whatever model an item's picture is drawn of.
    self.lock_world().set_listener(Self::VIEWPORT);
    self.lock_world().set_settings(settings.world.clone());
    self.send_options(settings);
    self.fit(window);
  }

  /// Returns what draws items' pictures with this view's renderer, opened by the first ask. Called on the main thread,
  /// which stops the renderer, so none opens after.
  pub(crate) fn get_icon_drawer(&self) -> &Arc<GameIconDrawer> {
    self.icon_drawer.get_or_init(|| {
      Arc::new(GameIconDrawer::new(
        IconRenderer::attach(self.queue.clone(), Arc::clone(&self.world), Self::ICON_VIEWPORT),
        self.icon_store.clone(),
      ))
    })
  }

  /// Applies `settings` from the next frame, including view features, upscaling and how the world plays. Window
  /// settings apply only at open.
  pub(crate) fn apply_settings(&self, settings: &GameSettings) {
    self.queue.send(RenderCommand::Settings {
      settings: settings.get_render_settings(),
    });
    self.lock_world().set_settings(settings.world.clone());
    self.send_options(settings);
  }

  /// Draws the window's frames while it is hidden, as if it showed, from the next frame: nothing of them is presented,
  /// and they are paced by the background limit while it is hidden (`RenderCommand::DrawHidden`).
  pub fn draw_hidden(&self) {
    self.is_drawn_hidden.store(true, Ordering::Release);
    self.queue.send(RenderCommand::DrawHidden { is_drawn: true });
  }

  /// Returns whether the window is drawn while hidden (`draw_hidden`).
  pub fn is_drawn_hidden(&self) -> bool {
    self.is_drawn_hidden.load(Ordering::Acquire)
  }

  /// Says whether a loading view covers the level, so it streams in at a load's pace whether it opens or a save is put
  /// in place (`World::set_covered`). The world, whose lock the render thread holds across its frame, is told only of a
  /// change.
  pub(crate) fn set_covered(&self, is_covered: bool) {
    if self.is_covered.swap(is_covered, Ordering::AcqRel) != is_covered {
      self.lock_world().set_covered(Self::VIEWPORT, is_covered);
    }
  }

  /// Paces frames by the background limit from the next frame while `is_background`, by the limit otherwise.
  pub(crate) fn set_background(&self, is_background: bool) {
    self.queue.send(RenderCommand::Background { is_background });
  }

  /// Sends view features and upscaling from `settings`, plus level volumes and debug view when the developer tools show
  /// them.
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

  /// Fits the view to `window`: drawable size in device pixels and device pixels per logical pixel.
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

  /// Draws with `modules` in place of the renderer's embedded shaders of the same names, from the next frame that
  /// builds no passes; a module whose override fails draws from its embedded source, warned of.
  pub(crate) fn override_shaders(&self, modules: BTreeMap<String, String>) {
    self.queue.send(RenderCommand::ShaderOverrides { modules });
  }

  /// Asks for a readback of the next finished window frame; none arrives while the window draws nothing.
  pub fn capture(&self) -> Receiver<XrfResult<RenderCaptureCopy>> {
    let (reply, answer) = mpsc::channel();

    self.queue.send(RenderCommand::Capture {
      id: Self::VIEWPORT,
      reply,
    });

    answer
  }

  /// Asks for a renderer screenshot of the next view frame: world and debug view only, without overlays, selection
  /// outline, helpers or UI overlay. None arrives while the view draws no scene, and the renderer reports why when it
  /// has none.
  pub fn screenshot(&self) -> Receiver<XrfResult<RenderCaptureCopy>> {
    Self::request_screenshot(&self.queue)
  }

  /// Returns the ask of a screenshot as [`Self::screenshot`] makes it, for another thread to make later.
  pub(crate) fn share_screenshot(&self) -> impl FnOnce() -> Receiver<XrfResult<RenderCaptureCopy>> + Send + 'static {
    let queue: RenderQueue = self.queue.clone();

    move || Self::request_screenshot(&queue)
  }

  /// Asks `queue` for a screenshot of the view's next frame (`screenshot`).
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

  /// Draws the overlay `frame` over the view from the next frame, applying its texture changes first.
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

  /// Shows `level` with the camera and day from `view` and the objects from `objects` instead of the level spawn.
  /// Returns the one-off sound target for the level, or `None` when the view was detached. Done under one lock, so no
  /// frame shows the level without them.
  pub(crate) fn show(
    &self,
    level: Arc<dyn WorldLevelSource>,
    view: Arc<dyn WorldViewProvider>,
    objects: Arc<dyn WorldObjectProvider>,
  ) -> Option<WorldOneShotSounds> {
    let mut world: MutexGuard<'_, World> = self.lock_world();
    let scene: Option<RenderSceneId> = world.show_level(Self::VIEWPORT, Some(level));

    // Under the world lock, which the render thread holds across its frame, so no report of the scene comes first.
    self.scene.store(
      scene.map_or(GameRenderSink::NO_SCENE, |scene| u64::from(scene.0)),
      Ordering::Release,
    );
    world.set_view_provider(Self::VIEWPORT, view);
    world.set_object_provider(Self::VIEWPORT, objects);
    world.set_covered(Self::VIEWPORT, self.is_covered.load(Ordering::Acquire));
    world.open_one_shot_sounds(Self::VIEWPORT)
  }

  /// Keeps `level` loaded beside the level shown, in place of any level preloaded before: the world streams it in with
  /// nothing on it playing and no object placed, as the simulation has not entered it.
  pub(crate) fn preload(&self, level: Arc<dyn WorldLevelSource>) {
    let mut world: MutexGuard<'_, World> = self.lock_world();
    let scene: RenderSceneId = world.load_level(level, Some(Arc::new(GameEmptyObjectProvider)));
    let before: Option<RenderSceneId> = self
      .preloaded
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .replace(scene);

    if let Some(before) = before.filter(|before| *before != scene) {
      world.unload_level(before);
    }
  }

  /// Reads `models` into the level preloaded ahead of the objects that will stand as them (`World::preload_models`).
  pub(crate) fn preload_models(&self, models: &[WorldObjectModel]) {
    let preloaded: Option<RenderSceneId> = *self.preloaded.lock().unwrap_or_else(PoisonError::into_inner);

    if let Some(scene) = preloaded {
      self.lock_world().preload_models(scene, models);
    }
  }

  /// Streams the level preloaded in at `priority`, until it is shown.
  pub(crate) fn set_preload_priority(&self, priority: StreamingPriority) {
    let preloaded: Option<RenderSceneId> = *self.preloaded.lock().unwrap_or_else(PoisonError::into_inner);

    if let Some(scene) = preloaded {
      self.lock_world().set_level_priority(scene, priority);
    }
  }

  /// Asks the renderer how far the level preloaded has loaded, answered on the render thread's next frame; `None` with
  /// no level preloaded.
  pub(crate) fn describe_preloaded_load(&self) -> Option<Receiver<Option<RenderLoadReport>>> {
    let scene: RenderSceneId = (*self.preloaded.lock().unwrap_or_else(PoisonError::into_inner))?;
    let (reply, answer) = mpsc::channel();

    self.queue.send(RenderCommand::DescribeSceneLoad { id: scene, reply });

    Some(answer)
  }

  /// Lets go of the level preloaded, which the world drops unless it is shown.
  pub(crate) fn unload_preloaded(&self) {
    let preloaded: Option<RenderSceneId> = self.preloaded.lock().unwrap_or_else(PoisonError::into_inner).take();

    if let Some(scene) = preloaded {
      self.lock_world().unload_level(scene);
    }
  }

  /// Hides the shown level: the world lets go of its scene, with the objects provider, and of the view provider, and
  /// the view forgets its load, readiness and settle, so the next level shown loads afresh and nothing of a stopped
  /// game stays held by the world.
  pub(crate) fn hide(&self) {
    let mut world: MutexGuard<'_, World> = self.lock_world();

    world.show_level(Self::VIEWPORT, None);
    world.release_view_provider(Self::VIEWPORT);
    self.scene.store(GameRenderSink::NO_SCENE, Ordering::Release);
    self.ready.store(false, Ordering::Release);
    *self.load.lock().unwrap_or_else(PoisonError::into_inner) = None;
    *self.settle.lock().unwrap_or_else(PoisonError::into_inner) = RenderSettleReport::default();
  }

  /// Detaches the view and stops the renderer in the order window drop needs: detach, detach handled, render thread
  /// stopped. The window may be dropped after.
  pub fn stop(self) {
    self.queue.send(RenderCommand::Detach { id: Self::VIEWPORT });
    self.lock_world().detach(Self::VIEWPORT);

    let handled: RenderWait = self.queue.wait_handled(Self::STOP_WAIT);
    let stopped: RenderWait = self.queue.stop(Self::STOP_WAIT);

    log::info!("Renderer stopped: detach {handled:?}, thread {stopped:?}");
  }

  /// Locks the world, which the render thread holds across its frame. Held only to store a request, so the main thread
  /// waits at most one frame.
  fn lock_world(&self) -> MutexGuard<'_, World> {
    self.world.lock().unwrap_or_else(PoisonError::into_inner)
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

  /// Draws at once, whatever scene the view shows.
  fn draw(&self, overlays: Vec<RenderOverlay>) {
    self.queue.send(RenderCommand::Overlays {
      id: Self::VIEWPORT,
      overlays,
      scene: None,
    });
  }

  /// Shows the level helpers of the volume kinds, which the level source reads and the view otherwise hides.
  fn show_volumes(&self, is_shown: bool, settings: &GameSettings) {
    self.is_volumes_shown.store(is_shown, Ordering::Release);
    self.send_options(settings);
  }

  /// Uses the renderer debug view over level data already on the GPU, including the AI map.
  fn show_debug_view(&self, view: RenderDebugView, settings: &GameSettings) {
    *self.debug_view.lock().unwrap_or_else(PoisonError::into_inner) = view;
    self.send_options(settings);
  }
}

impl GameSoundView for GameView {
  /// Copies under one short lock as the world schedules it: a few dozen microseconds at a walking pose.
  fn report_sound(&self) -> Option<WorldSceneSound> {
    self.lock_world().report_sound(Self::VIEWPORT)
  }

  /// Asks the world under one short lock; the track plays from the next level sound frame.
  fn play_music(&self, command: &WorldMusicCommand) -> bool {
    self.lock_world().command_music(Self::VIEWPORT, command)
  }
}

impl GameWeatherView for GameView {
  /// Asks the world under one short lock; the world reads the cycle on its workers and plays it from then.
  fn play_weather(&self, play: WorldWeatherPlay, transition: WorldWeatherTransition) {
    self.lock_world().play_weather(Self::VIEWPORT, play, transition);
  }

  fn play_weather_effect(&self, name: Option<&str>) {
    self.lock_world().play_weather_effect(Self::VIEWPORT, name);
  }

  /// Reads the sink copy, never the world.
  fn get_weather_report(&self) -> Option<WorldWeatherReport> {
    self.weather.lock().unwrap_or_else(PoisonError::into_inner).clone()
  }
}
