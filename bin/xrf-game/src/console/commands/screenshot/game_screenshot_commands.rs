use xrf_game_console::{ConsoleArgument, ConsoleCommand, ConsoleRegistry, ConsoleValue};

use crate::console::commands::screenshot::game_screenshot_command::GameScreenshotCommand;
use crate::console::game_console_family::GameConsoleFamily;
use crate::screenshot::game_screenshot_kind::GameScreenshotKind;

/// Console commands for screenshots: `screenshot`, taken off the main thread by the game's screenshot taker.
pub(crate) struct GameScreenshotCommands;

impl GameScreenshotCommands {
  /// Registers the screenshot command, completion offering each kind by name with what it holds.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(
      ConsoleCommand::of::<GameScreenshotCommand>().with_argument(ConsoleArgument::new(
        "kind",
        GameScreenshotKind::ALL.map(|kind| ConsoleValue::new(kind.get_name(), kind.describe())),
      )),
    );
  }
}
