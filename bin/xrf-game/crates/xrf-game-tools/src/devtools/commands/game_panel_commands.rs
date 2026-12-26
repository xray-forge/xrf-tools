use xrf_game_console::{ConsoleArgument, ConsoleCommand, ConsoleRegistry, ConsoleValue};
use xrf_game_devtools::DevtoolsPanelKind;

use crate::console::game_tools_family::GameToolsFamily;
use crate::devtools::commands::game_inspect_command::GameInspectCommand;
use crate::devtools::commands::game_panel_command::GamePanelCommand;
use crate::devtools::commands::game_tools_command::GameToolsCommand;

/// Console commands of the developer panels, tools mode and the inspected object, over the tools' `GamePanels`.
///
/// `panel` and `tools` work without a game and during replays; `inspect` reads the running game.
pub(crate) struct GamePanelCommands;

impl GamePanelCommands {
  /// Registers the panel commands, with each panel's title as its completion hint.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameToolsFamily>) {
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
