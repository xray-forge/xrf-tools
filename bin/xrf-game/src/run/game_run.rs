use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::task::Waker;
use std::thread;

use xrf_build_info::build_info;
use xrf_cache::AppCache;
use xrf_error::{XrfError, XrfResult};
use xrf_game_command::CommandSignature;
use xrf_game_endpoint::GameEndpoint;
use xrf_game_platform::PlatformWaker;
use xrf_game_presentation::{
  GameConsole, GameLayerContext, GameLayers, GameOverlay, GamePlay, GamePlayerLayer, GamePresentationLoad,
  GameQuitReason, GameRunEnd, GameScreenshotTaker, GameStartup, GameWindowInput,
};
use xrf_game_server::{GameLoadId, GameLoadRequest, GameReplayOutcome, GameServer, GameServerSaves};
use xrf_game_settings::{GameLoadedSettings, GameSettings, GameSettingsStore};
use xrf_game_tools::{GameControlLayer, GameScreenshotDirectories, GameTools, GameWaitLog};
use xrf_game_wire::{GameDescribeResult, GameLaunch};
use xrf_job::ExecutionRequest;
use xrf_logging::LogLevels;
use xrf_renderer::EmbeddedShaders;
use xrf_renderer_host::ProcessActivity;
use xrf_streaming::LoadWorkers;

use crate::arguments::game_window_input_argument::GameWindowInputArgument;
use crate::description::game_describer::GameDescriber;
use crate::directories::game_directories::GameDirectories;
use crate::launch::game_launch_endpoint::GameLaunchEndpoint;
use crate::launch::game_launch_plan::GameLaunchPlan;
use crate::launch::game_launch_run::GameLaunchRun;
use crate::launch::game_window_options::GameWindowOptions;
use crate::logging::game_log::GameLog;
use crate::run::game_app::GameApp;
use crate::run::game_run_console::GameRunConsole;

/// One game run: starts the game the command line asks for on its own thread, if any, then the app (window and
/// renderer) on the main thread, playing through the presentation layers built here (control endpoint when asked,
/// developer, player). It draws no game, a loading view or a game, as games start and stop, until a quit, and stops
/// everything in the order window drop needs.
pub struct GameRun;

impl GameRun {
  /// Exit code of `validate-configs` when a check failed, `xrf-cli`'s for a failed check, so a script tells configs to
  /// fix from a run that could not check them.
  pub(crate) const INVALID_CONFIGS_EXIT_CODE: u8 = 3;

  /// Runs what `plan` asks: a recording verified headless (`run_headless`), console lines run with no window
  /// (`GameRunConsole`), the tree's configs checked (`validate_configs`), the shaders exported, or a
  /// windowed run on its tree, starting the game it asks for, until the player or an agent quits, or a replay asked to
  /// end the run reaches its end; the console shows `log` records and sets its levels.
  ///
  /// # Errors
  ///
  /// Returns an error for a missing tree, a save or recording that does not read, a game started for the bridge that
  /// does not open (`GameSession::open`), a window, renderer, loop or endpoint that cannot start, or the
  /// `export-definition-docs` or `help` verb, which answers before any run.
  pub fn run(plan: &GameLaunchPlan, directories: &GameDirectories, log: GameLog) -> XrfResult<GameRunEnd> {
    let window: &GameWindowOptions = match &plan.run {
      GameLaunchRun::Verify(replay) => return Self::run_headless(plan, directories, replay),
      GameLaunchRun::Console {
        file,
        saves,
        is_development,
      } => {
        let mut server: GameServer<()> = Self::create_headless_server(plan, directories)?;

        if let Some(directory) = saves {
          server = server.with_saves(GameServerSaves::new(directory.clone()));
        }

        return GameRunConsole::new(server, log.levels, *is_development).run_input(file.as_deref());
      }
      GameLaunchRun::ValidateConfigs { is_json } => return Self::validate_configs(&plan.read_tree()?, *is_json),
      GameLaunchRun::ExportShaders { directory } => {
        Self::export_shaders(&plan.read_shader_directory(directory.as_deref())?)?;

        return Ok(GameRunEnd::Quit(GameQuitReason::ShadersExported));
      }
      GameLaunchRun::ExportDefinitionDocs { .. } | GameLaunchRun::Help { .. } => {
        return Err(XrfError::internal("the verb answers before any run starts"));
      }
      GameLaunchRun::Menu { window, .. }
      | GameLaunchRun::Start { window, .. }
      | GameLaunchRun::Load { window, .. }
      | GameLaunchRun::Replay { window, .. } => window,
    };

    Self::run_windowed(plan, window, directories, log)
  }

  /// Returns the process exit code of a run that ended so: 0 for a quit or a replay that passed, the one the bridge
  /// reads as a parting for one that parted ([`GameLaunch::PARTED_EXIT_CODE`]), [`Self::INVALID_CONFIGS_EXIT_CODE`] for
  /// configs that failed a check, and 1 for a console line that failed, the code a run that cannot run exits with.
  pub fn get_exit_code(end: &GameRunEnd) -> u8 {
    match end {
      GameRunEnd::Quit(_) => 0,
      GameRunEnd::LineFailed(_) => 1,
      GameRunEnd::ConfigsValidated { is_valid: true } => 0,
      GameRunEnd::ConfigsValidated { is_valid: false } => Self::INVALID_CONFIGS_EXIT_CODE,
      GameRunEnd::Replayed(verdict) => match verdict.get_outcome() {
        GameReplayOutcome::Passed => 0,
        GameReplayOutcome::Parted => GameLaunch::PARTED_EXIT_CODE,
      },
    }
  }

  /// Plays the windowed run `plan` asks for with its `window` options, as [`Self::run`] says.
  ///
  /// # Errors
  ///
  /// Returns what [`Self::run`] returns for a windowed run.
  fn run_windowed(
    plan: &GameLaunchPlan,
    window: &GameWindowOptions,
    directories: &GameDirectories,
    log: GameLog,
  ) -> XrfResult<GameRunEnd> {
    let loaded: GameLoadedSettings = GameSettings::load(&directories.get_settings_files(), window.preset, &window.sets);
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

    let start: Option<GameLoadRequest> = plan.read_start()?;
    // One queue for every load of the run: the game's reads and the view's share its priorities and its bound.
    let workers: LoadWorkers = LoadWorkers::new(Arc::new(ExecutionRequest::Auto.resolve().build_pool()?));
    // Made before the platform it wakes, for the threads that start before it: the load's, the endpoint's reader.
    let waker: PlatformWaker = PlatformWaker::default();
    let mut server: GameServer<GamePresentationLoad> = GameServer::new(
      plan.read_tree()?,
      plan.run.get_mode(),
      build_info!(),
      workers.clone(),
      waker.to_waker(),
    );

    if let Some(directory) = directories.get_saves_directory() {
      server = server.with_saves(GameServerSaves::new(directory));
    }

    let cache: Option<AppCache> = Self::open_cache(directories, plan.is_caching && settings.cache.is_enabled);

    if let Some(cache) = &cache {
      server = server.with_cache(cache);
      directories.prune_cache();
    }
    let is_starting: bool = start.is_some();
    // The load reads on the pool while the main thread starts the app, which needs no level: the renderer's own start
    // does not wait for the level's. A start no one watches that fails ends the run, so a bridge tells why and a check
    // exiting at its replay's end fails rather than wait at the menu.
    let launch: Option<GameLoadId> = start.map(|request| server.start(request, !plan.run.is_attended()));

    // Every part the tools create shares their state: the console, the endpoint's layer, the screenshot taker and the
    // overlay's half.
    let tools: GameTools = GameTools::default();
    let console: GameConsole = tools.create_console(log.levels);
    // It answers once the game started at launch stands ready, or the first frame is drawn with none started.
    let control: Option<GameControlLayer> =
      Self::start_endpoint(window, directories, &console, waker.to_waker())?.map(|endpoint| {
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
        screenshots: directories.get_screenshots_directory(),
        captures: directories.get_captures_directory(),
      },
      waker.to_waker(),
    )?;

    let mut app: GameApp = GameApp::start(window.display, settings, cache.as_ref(), workers, &waker)?;

    if window.is_drawn_hidden {
      app.view.draw_hidden();
      log::info!(
        "The window is drawn while hidden, at the background frame rate, and presents nothing meanwhile; the process \
         is kept from being throttled while its window is covered"
      );
    }

    // Held while the run lasts: an agent waits on the frames of a window nobody sees, which App Nap would slow.
    let _activity: Option<ProcessActivity> = (window.is_drawn_hidden || app.window.is_offscreen())
      .then(|| ProcessActivity::hold("Drawing a window nobody sees for an agent driving the game"));
    // Play, and with it the flow and the game's loop, ends before the app is stopped, however it ends: a panic in play
    // is held until the renderer has let go of the window, then goes on, so the process still ends as a panic does.
    let played: thread::Result<XrfResult<GameRunEnd>> = {
      // The presentation layers, topmost first: input runs down them, and they draw from the bottom up.
      let mut layers: GameLayers<GameLayerContext<'_>> = GameLayers::default();

      if let Some(control) = control {
        layers.push(control);
      }

      layers.push(GameOverlay::new(tools.create_overlay(log.tail, window.is_development)));
      layers.push(GamePlayerLayer::default());

      let mut play: GamePlay<'_> = GamePlay::new(
        GameLayerContext::new(
          &mut app.window,
          &app.view,
          // Play owns the run's settings; the console and, through it, the bridge borrow them a line at a time.
          GameSettingsStore::new(loaded, directories.get_settings_files()),
          server,
          Self::get_window_input(window.window_input),
          console,
          // Ends with play, before the app stops the renderer the screenshot writer's jobs wait on.
          screenshot_taker,
        )
        .with_launch(launch)
        .with_development(window.is_development),
        layers,
        GameStartup::new(&app.host),
      );
      let played: thread::Result<XrfResult<GameRunEnd>> =
        panic::catch_unwind(AssertUnwindSafe(|| play.run(&mut app.platform)));
      let context: &mut GameLayerContext<'_> = play.get_context_mut();

      // However play ended, what was changed while it ran is kept for the next run, as X-Ray saves its console's on
      // exit.
      Self::save_settings(&mut context.settings);
      // The game ends while the renderer still runs, so its level is let go as any stopped game's is.
      context.stop_game();

      played
    };

    app.stop();

    played.unwrap_or_else(|payload| panic::resume_unwind(payload))
  }

  /// Creates the console a run is assembled with (`GameTools::create_console`), over tools state of its own: every
  /// system's commands and the tools', `log level` setting `log_levels`. It needs no game, window or data, so the game
  /// describes its console from it before anything starts.
  pub(crate) fn create_console(log_levels: Arc<LogLevels>) -> GameConsole {
    GameTools::default().create_console(log_levels)
  }

  /// The signatures of the reads a run's control endpoint answers (`GameTools::list_reads`), alike in every run.
  pub(crate) fn list_reads() -> Vec<CommandSignature> {
    GameTools::list_reads()
  }

  /// Writes the shaders compiled into the game under `directory`, telling the terminal where.
  ///
  /// # Errors
  ///
  /// Returns an error when a directory cannot be created or a file cannot be written.
  #[expect(
    clippy::print_stdout,
    reason = "an export started from a terminal says where it wrote, not only in its log"
  )]
  fn export_shaders(directory: &Path) -> XrfResult<()> {
    let count: usize = EmbeddedShaders::export(directory)?;
    let written: String = format!("Wrote {count} shaders to {}", directory.display());

    log::info!("{written}");
    println!("{written}");

    Ok(())
  }

  /// Returns the window input mode `argument` names, logging once when it plays nothing.
  fn get_window_input(argument: GameWindowInputArgument) -> GameWindowInput {
    let window_input: GameWindowInput = GameWindowInput::from(argument);

    if !window_input.is_playing() {
      log::info!(
        target: GameLaunch::LOG_TARGET,
        "The window's keyboard, mouse and gamepads are ignored: only the control endpoint's input plays"
      );
    }

    window_input
  }

  /// The game's caches the run reads and keeps derived data in, when `is_caching` and the run has an own directory;
  /// with none, every load derives its data again.
  pub(crate) fn open_cache(directories: &GameDirectories, is_caching: bool) -> Option<AppCache> {
    if !is_caching {
      log::info!("Caching is off: every load derives its data from the tree again");

      return None;
    }

    directories.get_cache()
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

  /// Starts the control endpoint `window` asks for: standard input for a bridge child (`--mcp`), a listener for a
  /// bridge attaching to a hand-started game (`--listen`), or none. Its reader wakes the main thread through `waker` on
  /// each request. It offers what the run holds, described once here from `console`, the one play runs lines on, as
  /// `help --json` describes it (the console's registry does not change while the run lasts), at the run's level.
  fn start_endpoint(
    window: &GameWindowOptions,
    directories: &GameDirectories,
    console: &GameConsole,
    waker: Waker,
  ) -> XrfResult<Option<GameEndpoint>> {
    let describe = || GameDescribeResult {
      description: GameDescriber::describe_assembled(console),
      is_development: window.is_development,
    };

    Ok(Some(match window.endpoint {
      Some(GameLaunchEndpoint::Streams) => GameEndpoint::start(describe(), waker)?,
      Some(GameLaunchEndpoint::Listen) => {
        let directory: PathBuf = directories
          .get_attach_directory()
          .ok_or_else(|| XrfError::not_found("the game has no directory to write how to attach to it"))?;

        GameEndpoint::listen(&directory, describe(), waker)?
      }
      None => return Ok(None),
    }))
  }
}
