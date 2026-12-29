use std::io;
use std::panic::{self, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::Arc;
use std::task::Waker;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use xrf_cache::AppCache;
use xrf_error::{XrfError, XrfResult};
use xrf_game_endpoint::GameEndpoint;
use xrf_game_platform::PlatformWaker;
use xrf_game_presentation::{
  GameConsole, GameLayerContext, GameLayerParts, GameLayers, GameOverlay, GamePlay, GamePlayerLayer,
  GamePresentationLoad, GameRunContext, GameRunEnd, GameScreenshotTaker, GameStartup, GameWindowInput,
};
use xrf_game_server::{GameLoadId, GameLoadRequest, GameServer, GameServerSaves};
use xrf_game_settings::{GameLoadedSettings, GameSettings, GameSettingsStore};
use xrf_game_tools::{GameControlLayer, GameScreenshotDirectories, GameTools, GameWaitLog};
use xrf_game_wire::{GameDescribeResult, GameLaunch};
use xrf_job::{ExecutionRequest, ThreadHeartbeat};
use xrf_logging::LogTail;
use xrf_process::{Process, ProcessActivity};
use xrf_streaming::LoadWorkers;

use crate::crash::game_gpu_watch::GameGpuWatch;
use crate::description::game_describer::GameDescriber;
use crate::directories::game_directories::GameDirectories;
use crate::launch::windowed::game_launch_endpoint::GameLaunchEndpoint;
use crate::launch::windowed::game_windowed_plan::GameWindowedPlan;
use crate::logging::game_log::GameLog;
use crate::run::game_exit::GameExit;
use crate::run::windowed::game_app::GameApp;
use crate::run::windowed::game_shutdown_step::GameShutdownStep;
use crate::run::windowed::game_shutdown_watchdog::GameShutdownWatchdog;

/// Run in a window. It starts loading the game that the command line names, if any, then the window and renderer on the
/// main thread, and plays through the layers built here: control endpoint, developer tools, player.
///
/// It plays until a quit, through games started and stopped. It then hides the window and stops everything out of
/// sight, in the order that dropping the window needs.
pub(crate) struct GameRunWindowed<'a> {
  /// Options from the command line.
  plan: &'a GameWindowedPlan,
  /// Directories of the run's settings and files.
  directories: &'a GameDirectories,
  /// Context of the run.
  context: Arc<GameRunContext>,
}

impl<'a> GameRunWindowed<'a> {
  /// Time that the end of a stuck shutdown waits for the log.
  const LOG_LIMIT: Duration = Duration::from_secs(1);

  /// Creates the run of `plan`, with its files in `directories`, which play keeps up to date in `context`.
  pub(crate) fn new(
    plan: &'a GameWindowedPlan,
    directories: &'a GameDirectories,
    context: Arc<GameRunContext>,
  ) -> Self {
    Self {
      plan,
      directories,
      context,
    }
  }

  /// Plays until the player or an agent quits, or until the end of a replay started with `--exit-at-end`. The console
  /// shows the records of `log` and sets its levels.
  ///
  /// # Errors
  ///
  /// Returns an error for a missing tree, a save or recording that does not read, a game of an unattended run that does
  /// not open, or a window, renderer, loop or endpoint that cannot start.
  pub(crate) fn run(&self, log: GameLog) -> XrfResult<GameExit> {
    let heartbeat: ThreadHeartbeat = ThreadHeartbeat::start("main");

    // The start is one turn, so a window, sound or driver call that never returns is a freeze too.
    heartbeat.beat();

    let loaded: GameLoadedSettings = self.load_settings();
    let request: Option<GameLoadRequest> = self.plan.read_request()?;
    // One queue for every load, so the game's reads and the view's share its priorities and its limit.
    let workers: LoadWorkers = LoadWorkers::new(Arc::new(ExecutionRequest::Auto.resolve().build_pool()?));
    // Created before the platform that it wakes, for the threads that start earlier: the load's and the endpoint's
    // reader.
    let waker: PlatformWaker = PlatformWaker::default();
    let is_caching: bool = self.plan.tree.is_caching && loaded.settings.cache.is_enabled;
    let cache: Option<AppCache> = self.directories.open_cache(is_caching);

    self.context.note_caching(cache.is_some());

    let mut server: GameServer<GamePresentationLoad> =
      self.create_server(workers.clone(), cache.as_ref(), waker.to_waker())?;
    let is_starting: bool = request.is_some();
    // The load reads on the pool while the main thread starts the app, which needs no level. In an unattended run a
    // failed start ends the run, so a bridge or a script gets the error instead of a wait at the menu.
    let launch: Option<GameLoadId> = request.map(|request| server.start(request, !self.plan.is_attended()));

    // The menu shows the difficulties of the tree's definitions.
    if launch.is_none() {
      server.open_host();
    }

    // Shared by every part the tools create: the console, the endpoint's layer, the screenshot taker and the overlay's
    // half.
    let tools: GameTools = GameTools::default();
    let console: GameConsole = tools.create_console(log.levels);
    // It answers once the game started at launch is ready, or once the first frame is drawn without one.
    let control: Option<GameControlLayer> = self.start_endpoint(&console, waker.to_waker())?.map(|endpoint| {
      tools.create_control(
        endpoint,
        is_starting,
        GameWaitLog {
          watches: Arc::clone(&log.watches),
          waker: waker.to_waker(),
        },
      )
    });
    let screenshot_taker: Box<dyn GameScreenshotTaker> = tools.start_screenshots(
      GameScreenshotDirectories {
        screenshots: self.directories.get_screenshots_directory(),
        captures: self.directories.get_captures_directory(),
      },
      waker.to_waker(),
    )?;

    let mut app: GameApp = GameApp::start(
      self.plan.window.display,
      &loaded.settings,
      cache.as_ref(),
      workers,
      &waker,
      Arc::new(GameGpuWatch::new(Arc::clone(&self.context))),
    )?;
    let _activity: Option<ProcessActivity> = self.keep_drawing(&app);

    if self.plan.window.is_development {
      app.view.log_hitches();
    }

    let mut play: GamePlay<'_> = GamePlay::new(
      GameLayerContext::new(
        &mut app.window,
        &app.view,
        GameLayerParts {
          run: Arc::clone(&self.context),
          cache,
          // Play owns the run's settings; the console and the bridge borrow them a line at a time.
          settings: GameSettingsStore::new(loaded, self.directories.get_settings_files()),
          server,
          window_input: self.create_window_input(),
          console,
          // Dropped with play, before the app stops the renderer that the screenshot writer's jobs wait on.
          screenshot_taker,
        },
      )
      .with_launch(launch),
      self.create_layers(&tools, control, log.tail),
      GameStartup::new(&app.host),
    );
    // A panic is resumed once the game and the renderer stopped and the window closed.
    let played: thread::Result<XrfResult<GameRunEnd>> =
      panic::catch_unwind(AssertUnwindSafe(|| play.run(&mut app.platform, &heartbeat)));

    // The shutdown has a limit of its own.
    heartbeat.rest();

    let watchdog: GameShutdownWatchdog = Self::end_play(play.get_context_mut());

    // Play, with the flow and the game's loop, always ends before the app stops.
    drop(play);
    watchdog.enter(GameShutdownStep::Renderer);
    app.stop();
    drop(watchdog);

    played
      .unwrap_or_else(|payload| panic::resume_unwind(payload))
      .map(GameExit::from)
  }

  /// Reads the settings file and applies the command line's preset and values over it.
  fn load_settings(&self) -> GameLoadedSettings {
    let loaded: GameLoadedSettings = GameSettings::load(
      &self.directories.get_settings_files(),
      self.plan.window.preset,
      &self.plan.window.sets,
    );
    let settings: &GameSettings = &loaded.settings;

    log::info!(
      "Settings resolved: window {:?} {}x{}, antialiasing {:?}, shadows {} at {}",
      settings.window.mode,
      settings.window.width,
      settings.window.height,
      settings.view.antialiasing,
      if settings.view.shadows.is_enabled { "on" } else { "off" },
      settings.view.shadows.resolution
    );

    loaded
  }

  /// Creates the server of the run's games with the player's saves. It reads on `workers`, wakes the main thread
  /// through `waker` and keeps derived data in `cache`, if any, which is pruned meanwhile.
  ///
  /// # Errors
  ///
  /// Returns an error when no tree is found.
  fn create_server(
    &self,
    workers: LoadWorkers,
    cache: Option<&AppCache>,
    waker: Waker,
  ) -> XrfResult<GameServer<GamePresentationLoad>> {
    let mut server: GameServer<GamePresentationLoad> = GameServer::new(
      self.plan.tree.read_root()?,
      self.plan.start.get_mode(),
      self.context.get_info().build.clone(),
      workers,
      waker,
    );

    if let Some(directory) = self.directories.get_saves_directory() {
      server = server.with_saves(GameServerSaves::new(directory));
    }

    if let Some(cache) = cache {
      server = server.with_cache(cache);
      self.directories.prune_cache();
    }

    Ok(server)
  }

  /// Starts the control endpoint, if any: standard input for a bridge's child (`--mcp`), or a listener that a bridge
  /// attaches to (`--listen`). Its reader wakes the main thread through `waker` on each request.
  ///
  /// It offers the description of `console`, as `help --json` prints it, with the run's level. The description is made
  /// once here, since the console's registry does not change during the run.
  ///
  /// # Errors
  ///
  /// Returns an error for an endpoint that cannot start, or when there is no directory for the attach file.
  fn start_endpoint(&self, console: &GameConsole, waker: Waker) -> XrfResult<Option<GameEndpoint>> {
    let describe = || GameDescribeResult {
      description: GameDescriber::describe_assembled(console),
      is_development: self.plan.window.is_development,
    };

    Ok(Some(match self.plan.window.endpoint {
      Some(GameLaunchEndpoint::Streams) => GameEndpoint::start(describe(), waker)?,
      Some(GameLaunchEndpoint::Listen) => {
        let directory: PathBuf = self
          .directories
          .get_attach_directory()
          .ok_or_else(|| XrfError::not_found("the game has no directory to write how to attach to it"))?;

        GameEndpoint::listen(&directory, describe(), waker)?
      }
      None => return Ok(None),
    }))
  }

  /// Makes `app` draw while its window is hidden, when the run asks for it.
  ///
  /// While the returned activity is held, the system does not throttle the process, as App Nap would. A run that draws
  /// hidden or offscreen holds one, since an agent waits on its frames.
  fn keep_drawing(&self, app: &GameApp) -> Option<ProcessActivity> {
    let is_drawn_hidden: bool = self.plan.window.is_drawn_hidden;

    if is_drawn_hidden {
      app.view.draw_hidden();
      log::info!(
        "The window is drawn while hidden, at the background frame rate, and presents nothing meanwhile; the process \
         is kept from being throttled while its window is covered"
      );
    }

    (is_drawn_hidden || app.window.is_offscreen())
      .then(|| ProcessActivity::hold("Drawing a window nobody sees for an agent driving the game"))
  }

  /// Creates the run's window input, logging when it starts off.
  fn create_window_input(&self) -> GameWindowInput {
    let window_input: GameWindowInput = GameWindowInput::from(self.plan.window.window_input);

    if !window_input.is_playing() {
      log::info!(
        target: GameLaunch::LOG_TARGET,
        "The window's keyboard, mouse and gamepads are ignored: only the control endpoint's input plays"
      );
    }

    window_input
  }

  /// Creates the presentation layers, topmost first: input runs down them, and they draw from the bottom up. The
  /// overlay's drawer shows `log`.
  fn create_layers<'b>(
    &self,
    tools: &GameTools,
    control: Option<GameControlLayer>,
    log: Arc<LogTail>,
  ) -> GameLayers<GameLayerContext<'b>> {
    let mut layers: GameLayers<GameLayerContext<'b>> = GameLayers::default();

    if let Some(control) = control {
      layers.push(control);
    }

    layers.push(GameOverlay::new(
      tools.create_overlay(log, self.plan.window.is_development),
    ));
    layers.push(GamePlayerLayer::default());

    layers
  }

  /// Takes the ended play of `context` off the screen, then saves the settings and stops the game. Returns the watchdog
  /// of the shutdown, which the caller holds until the app stopped.
  fn end_play(context: &mut GameLayerContext<'_>) -> GameShutdownWatchdog {
    let watchdog: GameShutdownWatchdog = GameShutdownWatchdog::start(
      GameShutdownStep::Screen,
      GameLaunch::SHUTDOWN_LIMIT,
      Self::abandon_shutdown,
    );

    context.leave_screen();
    watchdog.enter(GameShutdownStep::Settings);
    // Saved however play ended, as X-Ray saves its console's settings on exit.
    Self::save_settings(&mut context.settings);
    watchdog.enter(GameShutdownStep::Game);
    // The game stops while the renderer still runs, so its level is released as any stopped game's is.
    context.stop_game();

    watchdog
  }

  /// Ends the process of a shutdown stuck at `step`, with [`GameExit::FAILURE_CODE`].
  fn abandon_shutdown(step: GameShutdownStep) {
    // Logged on another thread, since the one that is stuck may hold the log.
    let logged: io::Result<JoinHandle<()>> = thread::Builder::new().spawn(move || {
      log::error!(
        "The shutdown is stuck at {step:?} after {:?}, so the process ends without finishing it",
        GameLaunch::SHUTDOWN_LIMIT
      );
    });
    let deadline: Instant = Instant::now() + Self::LOG_LIMIT;

    while logged.as_ref().is_ok_and(|logged| !logged.is_finished()) && Instant::now() < deadline {
      thread::sleep(Duration::from_millis(5));
    }

    Process::terminate_current(GameExit::FAILURE_CODE)
  }

  /// Saves settings changed since the last save, if any, and logs it.
  fn save_settings(store: &mut GameSettingsStore) {
    let count: usize = store.count_unsaved();

    match store.save() {
      Ok(Some(file)) => log::info!("Saved {count} changed settings to '{}'", file.display()),
      Ok(None) => {}
      Err(error) => log::error!("The settings were not saved: {error}"),
    }
  }
}
