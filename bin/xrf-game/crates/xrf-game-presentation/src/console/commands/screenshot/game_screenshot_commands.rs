use xrf_game_console::{ConsoleArgument, ConsoleCommand, ConsoleRegistry, ConsoleValue};

use crate::console::commands::screenshot::game_screenshot_command::GameScreenshotCommand;
use crate::console::game_console_family::GameConsoleFamily;
use crate::screenshot::game_screenshot_kind::GameScreenshotKind;

/// Console commands for screenshots.
pub(crate) struct GameScreenshotCommands;

impl GameScreenshotCommands {
  /// Registers the screenshot command, whose completion offers each kind with its description.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(
      ConsoleCommand::of::<GameScreenshotCommand>().with_argument(ConsoleArgument::new(
        "kind",
        GameScreenshotKind::ALL.map(|kind| ConsoleValue::new(kind.get_name(), kind.describe())),
      )),
    );
  }
}
