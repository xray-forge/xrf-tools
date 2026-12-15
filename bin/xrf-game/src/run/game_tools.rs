use std::task::Waker;

use xrf_game_console::ConsoleRegistry;

use crate::console::game_console_family::GameConsoleFamily;
use crate::control::game_pose_commands::GamePoseCommands;
use crate::devtools::game_panel_commands::GamePanelCommands;
use crate::devtools::game_panels::GamePanels;
use crate::draw::game_draw_commands::GameDrawCommands;
use crate::layer::game_extensions::GameExtensions;
use crate::memory::game_memory_watch::GameMemoryWatch;
use crate::screenshot::file::game_screenshot_directories::GameScreenshotDirectories;
use crate::screenshot::game_screenshot_commands::GameScreenshotCommands;
use crate::screenshot::game_screenshot_writer::GameScreenshotWriter;
use crate::timing::game_loop_commands::GameLoopCommands;
use crate::timing::game_main_commands::GameMainCommands;
use crate::timing::game_main_times::GameMainTimes;
use crate::timing::game_render_commands::GameRenderCommands;

/// The developer tools the game is assembled with, in one place: the state each keeps, inserted into the extensions
/// the layer context holds and lends to console lines, and the console commands each registers.
pub(crate) struct GameTools;

impl GameTools {
  /// Starts the tools' state: open panels, process memory, main thread times and the screenshot writer filing into
  /// `screenshots`, which wakes the main thread through `waker` as each shot is answered and ends with play.
  ///
  /// # Errors
  ///
  /// Returns an error when the screenshot writer's thread cannot be started.
  pub(crate) fn start(screenshots: GameScreenshotDirectories, waker: Waker) -> std::io::Result<GameExtensions> {
    let mut extensions: GameExtensions = GameExtensions::default();

    extensions.insert(GamePanels::default());
    extensions.insert(GameMemoryWatch::default());
    extensions.insert(GameMainTimes::default());
    extensions.insert(GameScreenshotWriter::start(screenshots, waker)?);

    Ok(extensions)
  }

  /// Registers the tools' console commands: panels and tools mode, drawing, screenshots, loop, main thread and frame
  /// timing, and the pose.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    GamePanelCommands::register(registry);
    GameDrawCommands::register(registry);
    GameScreenshotCommands::register(registry);
    GameLoopCommands::register(registry);
    GameMainCommands::register(registry);
    GameRenderCommands::register(registry);
    GamePoseCommands::register(registry);
  }
}
