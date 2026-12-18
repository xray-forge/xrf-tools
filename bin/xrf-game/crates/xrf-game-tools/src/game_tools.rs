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

/// The developer tools the game is assembled with, in one place: their state (open panels, process memory), which
/// each part it creates shares, and the parts the root assembles: the console with the tools' commands, the screenshot
/// writer, the control endpoint's layer and the overlay's console in every run, and the overlay's developer half in a
/// development run only.
#[derive(Default)]
pub struct GameTools {
  pub(crate) state: Rc<RefCell<GameToolsState>>,
}

impl GameTools {
  /// Creates the game's console: presentation's commands, the server's among them, wrapped into the tools' with their
  /// own beside them (`GameToolsConsole`), every run alike, so a release run lists every command too; `log level`
  /// sets `log_levels`. Each command a declaration exposes to agents is its own system's (`camera pose` the camera
  /// group's), described from its declaration (`GameDescriber`); so is `screenshot`, presentation's.
  pub fn create_console(&self, log_levels: Arc<LogLevels>) -> GameConsole {
    GameConsole::new(
      log_levels,
      Box::new(GameToolsConsole::new(
        GameConsole::create_registry(),
        Rc::clone(&self.state),
      )),
    )
  }

  /// Starts the screenshot writer filing into `screenshots`, the game's screenshot taker in every run, which wakes the
  /// main thread through `waker` as each shot is answered and ends with play.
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

  /// Creates the control endpoint's layer for `endpoint`, ready once a game started at launch is played when
  /// `is_starting`, its waits watching `log` (`GameControlLayer`).
  pub fn create_control(&self, endpoint: GameEndpoint, is_starting: bool, log: GameWaitLog) -> GameControlLayer {
    GameControlLayer::new(endpoint, is_starting, log, Rc::clone(&self.state))
  }

  /// The signatures of the reads the control endpoint's layer answers, in the order it lists them, every run alike:
  /// what the game's description writes of them (`GameDescriber`).
  pub fn list_reads() -> Vec<CommandSignature> {
    GameReads::default().list_signatures()
  }

  /// Creates the overlay's tools half, its drawer showing `log`, lent to the game's overlay through its hooks: the
  /// developer tools' whole for a development run (`is_development`); a release run's is the console's half alone, the
  /// drawer and its keys with no readouts, menu bar, panels or drawing into the view, its development lines refused.
  pub fn create_overlay(&self, log: Arc<LogTail>, is_development: bool) -> Box<dyn GameOverlayTools> {
    if is_development {
      Box::new(GameToolsOverlay::new(log, Rc::clone(&self.state)))
    } else {
      Box::new(GameConsoleOverlay::new(log, Rc::clone(&self.state)))
    }
  }
}
