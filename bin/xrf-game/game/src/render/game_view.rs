use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::Waker;
use std::time::Duration;

use xrf_cache::AppCache;
use xrf_error::XrfResult;
use xrf_game_developer::{DeveloperFrame, DeveloperViewClick};
use xrf_game_platform::{PlatformSize, PlatformWindow};
use xrf_game_settings::GameSettings;
use xrf_level_source::LevelObjectKind;
use xrf_renderer::{
  RenderCapture, RenderCommand, RenderDebugView, RenderFrameReport, RenderHelperOptions, RenderLoadReport,
  RenderOverlay, RenderPick, RenderQueue, RenderRect, RenderScreenshot, RenderSelection, RenderViewOptions,
  RenderViewportId, RenderViewportLayout, RenderWait, RenderWindowHost, RenderWorkers, RenderWorld,
};
use xrf_renderer_host::DiskCacheStore;
use xrf_world::{
  World, WorldLevelSource, WorldMusicCommand, WorldObjectFeed, WorldSceneSound, WorldSoundCues, WorldViewFeed,
  WorldWeatherPlay, WorldWeatherReport, WorldWeatherTransition,
};

use crate::render::game_bundle::GameBundle;
use crate::render::game_draw_view::GameDrawView;
use crate::render::game_frame_times::GameFrameTimes;
use crate::render::game_pick_view::GamePickView;
use crate::render::game_render_sink::GameRenderSink;
use crate::render::game_world_sink::GameWorldSink;
use crate::sound::game_sound_view::GameSoundView;
use crate::weather::game_weather_view::GameWeatherView;

/// The game's one view of the world: the render queue and the world it draws, and the viewport filling the window.
pub struct GameView {
  queue: RenderQueue,
  world: Arc<Mutex<World>>,
  /// Whether the level shown stood ready, as the renderer reported it.
  ready: Arc<AtomicBool>,
  /// How far the level shown loaded, as the renderer last reported it.
  load: Arc<Mutex<Option<RenderLoadReport>>>,
  /// How many frames of the view the renderer drew.
  drawn: Arc<AtomicU64>,
  /// The latest frame report, shared with every reader until the next replaces it.
  frame: Arc<Mutex<Option<Arc<RenderFrameReport>>>>,
  /// The recent frame times, as the reports carried them.
  frame_times: Arc<Mutex<GameFrameTimes>>,
  /// Whether a layer was sent to draw over the view yet.
  is_layered: AtomicBool,
  /// The weather report the world last sent of the view, kept by its sink.
  weather: Arc<Mutex<Option<WorldWeatherReport>>>,
  /// Whether the level's own volumes are drawn, which the developer's tools switch: kept, so settings sent again keep
  /// them.
  is_volumes_shown: AtomicBool,
  /// The picture the developer's tools show in place of the finished frame: kept, so settings sent again keep it.
  debug_view: Mutex<RenderDebugView>,
}

impl GameView {
  /// The viewport that fills the game's window.
  pub const VIEWPORT: RenderViewportId = RenderViewportId(1);

  /// The level object kinds whose helpers are the level's volumes, as bits of `RenderHelperOptions::kinds`.
  const VOLUME_KINDS: [LevelObjectKind; 4] = [
    LevelObjectKind::SmartTerrains,
    LevelObjectKind::Restrictors,
    LevelObjectKind::Anomalies,
    LevelObjectKind::LevelChangers,
  ];

  /// How long stopping waits on the render thread at each turn.
  const STOP_WAIT: Duration = Duration::from_secs(5);

  /// The renderer and its world over `workers`, drawn as `settings` set it; the pipeline cache kept in `cache`.
  pub fn start(workers: RenderWorkers, settings: &GameSettings, cache: Option<&AppCache>) -> Self {
    let world: Arc<Mutex<World>> = Arc::new(Mutex::new(World::new(workers.clone())));
    let mut queue: RenderQueue = RenderQueue::new(
      workers,
      Arc::new(GameBundle::locate()),
      Arc::clone(&world) as Arc<Mutex<dyn RenderWorld>>,
    );

    if let Some(cache) = cache {
      queue = queue.with_cache_store(Arc::new(DiskCacheStore::new(cache)));
    }

    queue.send(RenderCommand::Settings {
      settings: settings.render,
    });

    Self {
      queue,
      world,
      ready: Arc::new(AtomicBool::new(false)),
      load: Arc::new(Mutex::new(None)),
      drawn: Arc::new(AtomicU64::new(0)),
      frame: Arc::new(Mutex::new(None)),
      frame_times: Arc::new(Mutex::new(GameFrameTimes::default())),
      is_layered: AtomicBool::new(false),
      weather: Arc::new(Mutex::new(None)),
      is_volumes_shown: AtomicBool::new(false),
      debug_view: Mutex::new(RenderDebugView::Final),
    }
  }

  /// Whether a layer was sent to draw over the view yet, so the frames drawn from then on are covered by it.
  pub fn is_layered(&self) -> bool {
    self.is_layered.load(Ordering::Acquire)
  }

  /// How many frames of the view the renderer drew so far.
  pub fn count_drawn(&self) -> u64 {
    self.drawn.load(Ordering::Acquire)
  }

  /// How far the level shown loaded, none before the renderer first reports it.
  pub fn get_load(&self) -> Option<RenderLoadReport> {
    *self.load.lock().unwrap_or_else(PoisonError::into_inner)
  }

  /// The latest frame report the renderer sent, the same to every reader until the next comes; none before the first.
  pub fn get_frame_report(&self) -> Option<Arc<RenderFrameReport>> {
    self.frame.lock().unwrap_or_else(PoisonError::into_inner).clone()
  }

  /// The recent frame times the renderer reported, held under a lock its thread takes once a report.
  pub(crate) fn get_frame_times(&self) -> &Mutex<GameFrameTimes> {
    &self.frame_times
  }

  /// Whether the level shown stood ready: every sector, particle and texture settled.
  pub fn is_ready(&self) -> bool {
    self.ready.load(Ordering::Acquire)
  }

  /// Draws the view into `window` through the `host` it presents to, with the view's features and upscaling from
  /// `settings`; `waker` wakes the main thread as the level shown first stands ready.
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
        ready: Arc::clone(&self.ready),
        load: Arc::clone(&self.load),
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
    self.send_options(settings);
    self.fit(window);
  }

  /// Draws with `settings` from the next frame: what every frame draws with, and the view's features and upscaling. The
  /// window's own settings apply only as it opens.
  pub fn apply_settings(&self, settings: &GameSettings) {
    self.queue.send(RenderCommand::Settings {
      settings: settings.render,
    });
    self.send_options(settings);
  }

  /// The view's features and upscaling from `settings`, and the level's volumes and the debug view where the
  /// developer's tools show them.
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

  /// Fits the view to `window` as it stands: its drawable size in device pixels, and how many of them a logical pixel
  /// spans.
  pub fn fit(&self, window: &PlatformWindow) {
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

  /// Asks for the window's next finished frame read back, answered on the receiver; none comes while the window draws
  /// nothing.
  pub fn capture(&self) -> Receiver<XrfResult<RenderCapture>> {
    let (reply, answer) = mpsc::channel();

    self.queue.send(RenderCommand::Capture {
      id: Self::VIEWPORT,
      reply,
    });

    answer
  }

  /// Asks for the view's next finished frame drawn again whole as the renderer's own screenshot draws it, answered on
  /// the receiver: the world and the debug view shown, with no overlay, no outline of the selection, no helper and no
  /// layer; none comes while the view draws no scene, and the renderer answers why where it has none to draw.
  pub fn screenshot(&self) -> Receiver<XrfResult<RenderCapture>> {
    // todo: keep the HUD layer in a clean shot once the game draws one: the renderer's screenshot draws no layer, and
    //  the view takes one layer a viewport, which the developer layer holds.
    let (reply, answer) = mpsc::channel();

    self.queue.send(RenderCommand::Screenshot {
      id: Self::VIEWPORT,
      screenshot: RenderScreenshot::default(),
      reply,
    });

    answer
  }

  /// Draws the developer layer's `frame` over the view from the next frame on, its texture changes applied first.
  pub fn draw_layer(&self, frame: DeveloperFrame) {
    let DeveloperFrame { textures, layer } = frame;

    if !textures.set.is_empty() || !textures.free.is_empty() {
      self.queue.send(RenderCommand::LayerTextures {
        id: Self::VIEWPORT,
        textures,
      });
    }

    self.queue.send(RenderCommand::Layer {
      id: Self::VIEWPORT,
      layer,
    });
    self.is_layered.store(true, Ordering::Release);
  }

  /// Shows `level`, its camera and the game's day given by `feed` and its objects by `objects` in place of the level's
  /// own spawn, and answers where the game plays its one-off sounds in it, which it plays into without the world from
  /// then on; none where the view was detached. All under one lock, so no frame shows the level without them.
  pub fn show(
    &self,
    level: Arc<dyn WorldLevelSource>,
    feed: Arc<dyn WorldViewFeed>,
    objects: Arc<dyn WorldObjectFeed>,
  ) -> Option<WorldSoundCues> {
    let mut world: MutexGuard<'_, World> = self.lock_world();

    world.show_level(Self::VIEWPORT, Some(level));
    world.set_view_feed(Self::VIEWPORT, feed);
    world.set_object_feed(Self::VIEWPORT, objects);
    world.open_sound_cues(Self::VIEWPORT)
  }

  /// Takes the view out of the window and stops the renderer, in the order the window's drop needs: detached, the
  /// detach handled, the render thread stopped. The window may be dropped after.
  pub fn stop(self) {
    self.queue.send(RenderCommand::Detach { id: Self::VIEWPORT });
    self.lock_world().detach(Self::VIEWPORT);

    let handled: RenderWait = self.queue.wait_handled(Self::STOP_WAIT);
    let stopped: RenderWait = self.queue.stop(Self::STOP_WAIT);

    log::info!("Renderer stopped: detach {handled:?}, thread {stopped:?}");
  }

  /// The world, behind the lock the render thread holds across its frame: held only for a call that stores what it is
  /// asked, so the main thread waits at most one frame's hold.
  fn lock_world(&self) -> MutexGuard<'_, World> {
    self.world.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

impl GamePickView for GameView {
  /// Passes glass and every other composited surface by, so the object behind a window is the one met.
  fn pick(&self, at: DeveloperViewClick) -> Receiver<XrfResult<RenderPick>> {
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

  /// Drawn at once, whichever scene the view shows.
  fn draw(&self, overlays: Vec<RenderOverlay>) {
    self.queue.send(RenderCommand::Overlays {
      id: Self::VIEWPORT,
      overlays,
      scene: None,
    });
  }

  /// The level's helpers of those kinds, which the level source already reads and the view otherwise hides.
  fn show_volumes(&self, is_shown: bool, settings: &GameSettings) {
    self.is_volumes_shown.store(is_shown, Ordering::Release);
    self.send_options(settings);
  }

  /// The renderer's own debug view, reading what the level already holds on the GPU, the AI map among it.
  fn show_debug_view(&self, view: RenderDebugView, settings: &GameSettings) {
    *self.debug_view.lock().unwrap_or_else(PoisonError::into_inner) = view;
    self.send_options(settings);
  }
}

impl GameSoundView for GameView {
  /// Copied under one short lock, as the world schedules it: a few dozen microseconds at a walking pose.
  fn report_sound(&self) -> Option<WorldSceneSound> {
    self.lock_world().report_sound(Self::VIEWPORT)
  }

  /// Asks the world under one short lock; a track asked plays from the level's next sound frame.
  fn play_music(&self, command: &WorldMusicCommand) -> bool {
    self.lock_world().command_music(Self::VIEWPORT, command)
  }
}

impl GameWeatherView for GameView {
  /// Asks the world under one short lock; the world reads a cycle on its workers and plays it from then.
  fn play_weather(&self, play: WorldWeatherPlay, transition: WorldWeatherTransition) {
    self.lock_world().play_weather(Self::VIEWPORT, play, transition);
  }

  fn play_weather_effect(&self, name: Option<&str>) {
    self.lock_world().play_weather_effect(Self::VIEWPORT, name);
  }

  /// Read from what the sink kept, never from the world.
  fn get_weather_report(&self) -> Option<WorldWeatherReport> {
    self.weather.lock().unwrap_or_else(PoisonError::into_inner).clone()
  }
}
