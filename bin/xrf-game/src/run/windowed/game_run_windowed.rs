use std::panic::{self, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::Arc;
use std::task::Waker;
use std::thread;

use xrf_build_info::build_info;
use xrf_cache::AppCache;
use xrf_error::{XrfError, XrfResult};
use xrf_game_endpoint::GameEndpoint;
use xrf_game_platform::{Platform, PlatformWaker};
use xrf_game_presentation::{
  GameConsole, GameLayerContext, GameLayers, GameOverlay, GamePlay, GamePlayerLayer, GamePresentationLoad, GameRunEnd,
  GameScreenshotTaker, GameStartup, GameWindowInput,
};
use xrf_game_server::{GameLoadId, GameLoadRequest, GameServer, GameServerSaves};
use xrf_game_settings::{GameLoadedSettings, GameSettings, GameSettingsStore};
use xrf_game_tools::{GameControlLayer, GameScreenshotDirectories, GameTools, GameWaitLog};
use xrf_game_wire::{GameDescribeResult, GameLaunch};
use xrf_job::ExecutionRequest;
use xrf_logging::LogTail;
use xrf_renderer_host::ProcessActivity;
use xrf_streaming::LoadWorkers;

use crate::description::game_describer::GameDescriber;
use crate::directories::game_directories::GameDirectories;
use crate::launch::windowed::game_launch_endpoint::GameLaunchEndpoint;
use crate::launch::windowed::game_windowed_plan::GameWindowedPlan;
use crate::logging::game_log::GameLog;
use crate::run::game_exit::GameExit;
use crate::run::windowed::game_app::GameApp;

/// A run in a window: starts the game the command line asks for on its own thread, if any, then the app (window and
/// renderer) on the main thread, playing through the presentation layers built here (control endpoint when asked,
/// developer, player). It draws no game, a loading view or a game, as games start and stop, until a quit, and stops
/// everything in the order window drop needs.
pub(crate) struct GameRunWindowed<'a> {
  /// What the command line asks of the run.
  plan: &'a GameWindowedPlan,
  /// Where the run reads its settings and writes its files.
  directories: &'a GameDirectories,
}

impl<'a> GameRunWindowed<'a> {
  /// Creates the run `plan` asks for, its files in `directories`.
  pub(crate) fn new(plan: &'a GameWindowedPlan, directories: &'a GameDirectories) -> Self {
    Self { plan, directories }
  }

  /// Plays until the player or an agent quits, or a replay asked to end the run reaches its end; the console shows
  /// `log` records and sets its levels.
  ///
  /// # Errors
  ///
  /// Returns an error for a missing tree, a save or recording that does not read, a game started for the bridge that
  /// does not open (`GameSession::open`), or a window, renderer, loop or endpoint that cannot start.
  pub(crate) fn run(&self, log: GameLog) -> XrfResult<GameExit> {
    let loaded: GameLoadedSettings = self.load_settings();
    let request: Option<GameLoadRequest> = self.plan.read_request()?;
    // One queue for every load of the run: the game's reads and the view's share its priorities and its bound.
    let workers: LoadWorkers = LoadWorkers::new(Arc::new(ExecutionRequest::Auto.resolve().build_pool()?));
    // Made before the platform it wakes, for the threads that start before it: the load's, the endpoint's reader.
    let waker: PlatformWaker = PlatformWaker::default();
    let cache: Option<AppCache> = self
      .directories
      .open_cache(self.plan.tree.is_caching && loaded.settings.cache.is_enabled);
    let mut server: GameServer<GamePresentationLoad> =
      self.create_server(workers.clone(), cache.as_ref(), waker.to_waker())?;
    let is_starting: bool = request.is_some();
    // The load reads on the pool while the main thread starts the app, which needs no level: the renderer's own start
    // does not wait for the level's. A start no one watches that fails ends the run, so a bridge tells why and a check
    // exiting at its replay's end fails rather than wait at the menu.
    let launch: Option<GameLoadId> = request.map(|request| server.start(request, !self.plan.is_attended()));

    // Every part the tools create shares their state: the console, the endpoint's layer, the screenshot taker and the
    // overlay's half.
    let tools: GameTools = GameTools::default();
    let console: GameConsole = tools.create_console(log.levels);
    // It answers once the game started at launch stands ready, or the first frame is drawn with none started.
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
    )?;
    let _activity: Option<ProcessActivity> = self.keep_drawing(&app);

    // Play, and with it the flow and the game's loop, ends before the app is stopped, however it ends.
    let played: thread::Result<XrfResult<GameRunEnd>> = {
      let mut play: GamePlay<'_> = GamePlay::new(
        GameLayerContext::new(
          &mut app.window,
          &app.view,
          // Play owns the run's settings; the console and, through it, the bridge borrow them a line at a time.
          GameSettingsStore::new(loaded, self.directories.get_settings_files()),
          server,
          self.create_window_input(),
          console,
          // Ends with play, before the app stops the renderer the screenshot writer's jobs wait on.
          screenshot_taker,
        )
        .with_launch(launch)
        .with_development(self.plan.window.is_development),
        self.create_layers(&tools, control, log.tail),
        GameStartup::new(&app.host),
      );

      Self::play(&mut play, &mut app.platform)
    };

    app.stop();

    played
      .unwrap_or_else(|payload| panic::resume_unwind(payload))
      .map(GameExit::from)
  }

  /// Reads the settings the run plays with: the settings file's, under the command line's preset and values.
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

  /// Creates the server of the run's games, reading on `workers` and waking the main thread through `waker`, with the
  /// player's saves and, when the run has one, `cache`, which is pruned meanwhile.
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
      build_info!(),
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

  /// Starts the control endpoint the run asks for: standard input for a bridge child (`--mcp`), a listener for a
  /// bridge attaching to a hand-started game (`--listen`), or none. Its reader wakes the main thread through `waker` on
  /// each request. It offers what the run holds, described once here from `console`, the one play runs lines on, as
  /// `help --json` describes it (the console's registry does not change while the run lasts), at the run's level.
  ///
  /// # Errors
  ///
  /// Returns an error for an endpoint that cannot start, or no directory to write how to attach to it.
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

  /// Keeps `app` drawing where nobody sees its window: hidden, when the run asks for it, and unthrottled by the system
  /// while the activity returned is held, as an agent waits on the frames, which App Nap would slow.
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

  /// Creates the window input the run asks for, logging once when it plays nothing.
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

  /// Runs `play` on `platform` to its end, then saves the settings and stops the game. A panic in play is held for the
  /// caller, which lets the renderer go of the window before it goes on, so the process still ends as a panic does.
  fn play(play: &mut GamePlay<'_>, platform: &mut Platform) -> thread::Result<XrfResult<GameRunEnd>> {
    let played: thread::Result<XrfResult<GameRunEnd>> = panic::catch_unwind(AssertUnwindSafe(|| play.run(platform)));
    let context: &mut GameLayerContext<'_> = play.get_context_mut();

    // However play ended, what was changed while it ran is kept for the next run, as X-Ray saves its console's on exit.
    Self::save_settings(&mut context.settings);
    // The game ends while the renderer still runs, so its level is let go as any stopped game's is.
    context.stop_game();

    played
  }

  /// Saves settings changed since the last save and logs it; does nothing when none changed.
  fn save_settings(store: &mut GameSettingsStore) {
    let count: usize = store.count_unsaved();

    match store.save() {
      Ok(Some(file)) => log::info!("Saved {count} changed settings to '{}'", file.display()),
      Ok(None) => {}
      Err(error) => log::error!("The settings were not saved: {error}"),
    }
  }
}
