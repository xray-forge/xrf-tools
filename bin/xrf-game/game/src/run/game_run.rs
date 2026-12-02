use std::path::PathBuf;
use std::sync::Arc;
use std::task::Waker;

use rayon::ThreadPool;
use xrf_error::{XrfError, XrfResult};
use xrf_game_mcp::GameEndpoint;
use xrf_game_platform::PlatformWaker;
use xrf_game_settings::{GameSettings, GameSettingsStore};
use xrf_job::ExecutionRequest;

use crate::arguments::game_arguments::GameArguments;
use crate::console::game_console::GameConsole;
use crate::control::game_control::GameControl;
use crate::control::game_wait_log::GameWaitLog;
use crate::developer::game_developer::GameDeveloper;
use crate::directories::game_directories::GameDirectories;
use crate::input::game_window_input::GameWindowInput;
use crate::layer::game_layer_context::GameLayerContext;
use crate::layer::game_layers::GameLayers;
use crate::layer::game_player_layer::GamePlayerLayer;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_stage::GameLoadStage;
use crate::logging::game_log::GameLog;
use crate::run::game_flow::GameFlow;
use crate::run::game_play::GamePlay;
use crate::run::game_shell::GameShell;
use crate::screenshot::file::game_screenshot_folders::GameScreenshotFolders;
use crate::screenshot::game_screenshot_writer::GameScreenshotWriter;
use crate::session::game_load_request::GameLoadRequest;

/// One game run: starts the requested load on its own thread, then the shell (window and renderer) on the main thread,
/// playing through the presentation layers built here (control endpoint when asked, developer, player). It draws the
/// loading view, then the game, until a quit, and stops everything in the order window drop needs.
pub struct GameRun;

impl GameRun {
  /// Plays the level `arguments` name until the player or an agent quits; the console shows `log` records and sets its
  /// levels.
  ///
  /// # Errors
  ///
  /// Returns an error for a missing tree or level, a game that does not open (`GameSession::open`), or a window,
  /// renderer, loop or endpoint that cannot start.
  pub fn run(
    arguments: &GameArguments,
    settings: &GameSettings,
    directories: &GameDirectories,
    log: GameLog,
  ) -> XrfResult<()> {
    let request: GameLoadRequest = arguments.read_request()?;
    let pool: Arc<ThreadPool> = Arc::new(ExecutionRequest::Auto.resolve().build_pool()?);
    let progress: Arc<GameLoadProgress> = Arc::new(GameLoadProgress::new(&GameLoadStage::LAUNCH));
    // The load reads on the pool while the main thread starts the shell, which needs no level: the renderer's own
    // start no longer waits for the level's.
    // Made before the platform it wakes, for the threads that start before it: the load's, the endpoint's reader.
    let waker: PlatformWaker = PlatformWaker::default();
    let flow: GameFlow = GameFlow::launch(&request, Arc::clone(&pool), Arc::clone(&progress), waker.to_waker())?;
    let control: Option<GameControl> = Self::start_control(
      arguments,
      &request.level,
      directories,
      GameWaitLog {
        watches: Arc::clone(&log.watches),
        waker: waker.to_waker(),
      },
    )?;

    let screenshots: GameScreenshotWriter =
      GameScreenshotWriter::start(GameScreenshotFolders::of(directories), waker.to_waker())?;

    progress.begin(GameLoadStage::Renderer);

    let mut shell: GameShell = GameShell::start(&request.level, settings, directories, &pool, &waker)?;
    // Play, and with it the flow and the game's loop, ends before the shell is stopped, however it ends.
    let played: XrfResult<()> = {
      // The presentation layers, topmost first: input runs down them, and they draw from the bottom up.
      let mut layers: GameLayers<GameLayerContext<'_>> = GameLayers::default();

      if let Some(control) = control {
        layers.push(control);
      }

      layers.push(GameDeveloper::new(log.tail));
      layers.push(GamePlayerLayer::default());

      let mut play: GamePlay<'_> = GamePlay::new(
        GameLayerContext::new(
          &mut shell.window,
          &shell.view,
          // Play owns the run's settings; the console and, through it, the bridge borrow them a line at a time.
          GameSettingsStore::new(settings.clone(), directories.get_settings_files()),
          flow,
          Self::get_window_input(arguments),
          GameConsole::new(log.levels),
          // Ends with play, before the shell stops the renderer its jobs wait on.
          screenshots,
        ),
        layers,
      );
      let played: XrfResult<()> = play.run(&mut shell.platform);

      // However play ended, what was changed while it ran is kept for the next run, as X-Ray saves its console's on
      // exit.
      Self::save_settings(&mut play.get_context_mut().settings);

      played
    };

    shell.stop();

    played
  }

  /// Returns the window input mode from `arguments`, logging once when it plays nothing.
  fn get_window_input(arguments: &GameArguments) -> GameWindowInput {
    let window_input: GameWindowInput = GameWindowInput::of_argument(arguments.window_input);

    if !window_input.is_playing() {
      log::info!("The window's keyboard, mouse and gamepads are ignored: only the control endpoint's input plays");
    }

    window_input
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

  /// Starts the control endpoint `arguments` ask for: standard input for a bridge child (`--mcp`), a listener for a
  /// bridge attaching to a hand-started game (`--listen`), or none. Its reader wakes the main thread through the `log`
  /// waker on each request, and its waits watch `log`.
  fn start_control(
    arguments: &GameArguments,
    level_name: &str,
    directories: &GameDirectories,
    log: GameWaitLog,
  ) -> XrfResult<Option<GameControl>> {
    let waker: Waker = log.waker.clone();
    let endpoint: GameEndpoint = if arguments.mcp {
      GameEndpoint::start(waker)?
    } else if arguments.listen {
      let directory: PathBuf = directories
        .get_attach_directory()
        .ok_or_else(|| XrfError::new_not_found_error("the game has no folder to write how to attach to it"))?;

      GameEndpoint::listen(&directory, level_name, waker)?
    } else {
      return Ok(None);
    };

    Ok(Some(GameControl::new(endpoint, level_name, log)))
  }
}
