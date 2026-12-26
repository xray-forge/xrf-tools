use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::task::Waker;

use xrf_game_command::CommandSignature;
use xrf_game_endpoint::GameEndpoint;
use xrf_game_presentation::{GameConsole, GameOverlayTools, GameScreenshotTaker};
use xrf_logging::{LogLevels, LogTail};

use crate::console::game_tools_console::GameToolsConsole;
use crate::control::game_control_layer::GameControlLayer;
use crate::control::game_wait_log::GameWaitLog;
use crate::control::read::game_reads::GameReads;
use crate::game_tools_state::GameToolsState;
use crate::overlay::game_console_overlay::GameConsoleOverlay;
use crate::overlay::game_tools_overlay::GameToolsOverlay;
use crate::screenshot::file::game_screenshot_directories::GameScreenshotDirectories;
use crate::screenshot::game_screenshot_writer::GameScreenshotWriter;
use crate::screenshot::game_screenshots::GameScreenshots;

/// Developer tools the root assembles the game with: their shared state, and a constructor for each part.
///
/// The console, screenshot writer and control layer are the same in every run. A release run's overlay has only the
/// console.
#[derive(Default)]
pub struct GameTools {
  pub(crate) state: Rc<RefCell<GameToolsState>>,
}

impl GameTools {
  /// Creates the game's console: presentation's commands, the server's among them, with the tools' own beside them.
  ///
  /// Every run registers every command, so a release run also lists the development ones. `log level` sets
  /// `log_levels`.
  pub fn create_console(&self, log_levels: Arc<LogLevels>) -> GameConsole {
    GameConsole::new(
      log_levels,
      Box::new(GameToolsConsole::new(
        GameConsole::create_registry(),
        Rc::clone(&self.state),
      )),
    )
  }

  /// Starts the screenshot writer, which files into `screenshots` and wakes the main thread through `waker` after each
  /// shot.
  ///
  /// It serves every run and ends when dropped.
  ///
  /// # Errors
  ///
  /// Returns an error when the writer's thread cannot be started.
  pub fn start_screenshots(
    &self,
    screenshots: GameScreenshotDirectories,
    waker: Waker,
  ) -> std::io::Result<Box<dyn GameScreenshotTaker>> {
    Ok(Box::new(GameScreenshots::new(
      GameScreenshotWriter::start(screenshots, waker)?,
      Rc::clone(&self.state),
    )))
  }

  /// Creates the control layer for `endpoint`, with waits watching `log`.
  ///
  /// With `is_starting`, readiness waits until the game started at launch is played.
  pub fn create_control(&self, endpoint: GameEndpoint, is_starting: bool, log: GameWaitLog) -> GameControlLayer {
    GameControlLayer::new(endpoint, is_starting, log, Rc::clone(&self.state))
  }

  /// Lists the signatures of the control endpoint's reads in order, for the game's description; they are the same in
  /// every run.
  pub fn list_reads() -> Vec<CommandSignature> {
    GameReads::default().list_signatures()
  }

  /// Creates the tools' half of the overlay, with a drawer showing `log`.
  ///
  /// A development run (`is_development`) gets the whole tools. A release run gets only the drawer and its keys,
  /// without readouts, menu bar, panels or drawings, and its development lines are refused.
  pub fn create_overlay(&self, log: Arc<LogTail>, is_development: bool) -> Box<dyn GameOverlayTools> {
    if is_development {
      Box::new(GameToolsOverlay::new(log, Rc::clone(&self.state)))
    } else {
      Box::new(GameConsoleOverlay::new(log, Rc::clone(&self.state)))
    }
  }
}
