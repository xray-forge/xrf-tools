use xrf_game_console::{ConsoleArgument, ConsoleCommand, ConsoleRegistry, ConsoleValue};
use xrf_game_devtools::DevtoolsPanelKind;

use crate::console::game_console_family::GameConsoleFamily;
use crate::tools::devtools::commands::game_inspect_command::GameInspectCommand;
use crate::tools::devtools::commands::game_panel_command::GamePanelCommand;
use crate::tools::devtools::commands::game_tools_command::GameToolsCommand;

/// Console commands for developer panels, tools mode and the inspected object, run on the open panels the game is
/// assembled with (`GamePanels`). `panel` and `tools` belong to presentation and work without a game and during
/// replays; `inspect` reads the running game.
pub(crate) struct GamePanelCommands;

impl GamePanelCommands {
  /// Registers panel commands, completion offering each panel by name with its title.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(
      ConsoleCommand::of::<GamePanelCommand>().with_argument(ConsoleArgument::new(
        "name",
        DevtoolsPanelKind::ALL.map(|kind| ConsoleValue::new(kind.get_name(), kind.get_title())),
      )),
    );
    registry.register(ConsoleCommand::of::<GameInspectCommand>());
    registry.register(ConsoleCommand::of::<GameToolsCommand>());
  }
}
