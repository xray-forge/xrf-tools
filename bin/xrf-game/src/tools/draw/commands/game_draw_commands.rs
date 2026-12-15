use xrf_game_console::{ConsoleArgument, ConsoleCommand, ConsoleRegistry, ConsoleValue};

use crate::console::game_console_family::GameConsoleFamily;
use crate::tools::draw::commands::game_draw_command::GameDrawCommand;
use crate::tools::draw::commands::game_view_debug_command::GameViewDebugCommand;
use crate::tools::draw::game_debug_view::GameDebugView;
use crate::tools::draw::game_draw_kind::GameDrawKind;

/// Console commands for tool drawings and debug views, kept with the open panels the game is assembled with
/// (`GamePanels`). They belong to presentation, are never saved, recorded or sent to the loop, and work without a game,
/// while paused and during replays. The View menu runs them as lines.
pub(crate) struct GameDrawCommands;

impl GameDrawCommands {
  /// The view group's name, beside the `view.` settings: its verb shows a debug picture; its name alone lists it.
  pub(crate) const VIEW: &'static str = "view";

  /// Registers drawing commands, completion offering each kind and view by name with its title.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(
      ConsoleCommand::of::<GameDrawCommand>().with_argument(ConsoleArgument::new(
        "kind",
        GameDrawKind::ALL.map(|kind| ConsoleValue::new(kind.get_name(), kind.get_title())),
      )),
    );
    registry.register(
      ConsoleCommand::of::<GameViewDebugCommand>().with_argument(ConsoleArgument::new(
        "view",
        GameDebugView::ALL.map(|view| ConsoleValue::new(view.get_name(), view.get_title())),
      )),
    );
  }
}
