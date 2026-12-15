use std::sync::Arc;
use std::task::Waker;

use xrf_game_console::ConsoleRegistry;
use xrf_game_presentation::{GameConsoleFamily, GameExtensions, GameMainTimes, GameOverlayTools, GameScreenshotTaker};
use xrf_logging::LogTail;

use crate::devtools::commands::game_panel_commands::GamePanelCommands;
use crate::devtools::game_panels::GamePanels;
use crate::draw::commands::game_draw_commands::GameDrawCommands;
use crate::memory::game_memory_watch::GameMemoryWatch;
use crate::overlay::game_tools_overlay::GameToolsOverlay;
use crate::screenshot::file::game_screenshot_directories::GameScreenshotDirectories;
use crate::screenshot::game_screenshot_writer::GameScreenshotWriter;
use crate::timing::commands::game_timings_commands::GameTimingsCommands;

/// The developer tools the game is assembled with, in one place: the state each keeps, inserted into the extensions
/// the layer context holds and lends to console lines, and the console commands each registers, in every run; and the
/// overlay's developer half, in a development run only.
pub struct GameTools;

impl GameTools {
  /// Starts the tools' state: open panels, process memory, main thread times and the screenshot writer filing into
  /// `screenshots`, the game's screenshot taker, which wakes the main thread through `waker` as each shot is answered
  /// and ends with play. Every run starts it all, so where the game stands reads the same in each.
  ///
  /// # Errors
  ///
  /// Returns an error when the screenshot writer's thread cannot be started.
  pub fn start(screenshots: GameScreenshotDirectories, waker: Waker) -> std::io::Result<GameExtensions> {
    let mut extensions: GameExtensions = GameExtensions::default();

    extensions.insert(GamePanels::default());
    extensions.insert(GameMemoryWatch::default());
    extensions.insert(GameMainTimes::default());
    extensions.insert::<Box<dyn GameScreenshotTaker>>(Box::new(GameScreenshotWriter::start(screenshots, waker)?));

    Ok(extensions)
  }

  /// Registers the tools' console commands: panels and tools mode, drawing, and the timings of the loop, the main
  /// thread and the frames. Each command a declaration exposes to agents is its own system's (`camera pose` the camera
  /// group's), registered there and described from its declaration (`GameDescriber`); so is `screenshot`,
  /// presentation's, which the console registers itself.
  pub fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    GamePanelCommands::register(registry);
    GameDrawCommands::register(registry);
    GameTimingsCommands::register(registry);
  }

  /// Creates the overlay's developer half for a development run (`is_development`), its drawer showing `log`, lent to
  /// the game's overlay through its hooks; a release run's is `()`, the overlay with no tools: no drawer or tools keys,
  /// readouts, menu bar, panels or drawing into the view, the player's half alone.
  pub fn overlay(log: Arc<LogTail>, is_development: bool) -> Box<dyn GameOverlayTools> {
    if is_development {
      Box::new(GameToolsOverlay::new(log))
    } else {
      Box::new(())
    }
  }
}
