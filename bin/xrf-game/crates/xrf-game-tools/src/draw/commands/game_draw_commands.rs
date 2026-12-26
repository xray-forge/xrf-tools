use xrf_game_console::{ConsoleArgument, ConsoleCommand, ConsoleRegistry, ConsoleValue};

use crate::console::game_tools_family::GameToolsFamily;
use crate::draw::commands::game_draw_command::GameDrawCommand;
use crate::draw::commands::game_view_debug_command::GameViewDebugCommand;
use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;

/// Console commands of the tools' drawings and debug views, `draw` and `view debug`.
pub(crate) struct GameDrawCommands;

impl GameDrawCommands {
  /// Name of the view group, shared with the `view.` settings.
  pub(crate) const VIEW: &'static str = "view";

  /// Registers the drawing commands, with each kind's and view's title as its completion hint.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameToolsFamily>) {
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
