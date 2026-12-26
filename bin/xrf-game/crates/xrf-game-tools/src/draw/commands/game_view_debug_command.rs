use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, CommandRefusal, Development};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};

use crate::console::game_tools_family::GameToolsFamily;
use crate::console::game_tools_line::GameToolsLine;
use crate::devtools::game_panels::GamePanels;
use crate::draw::commands::game_draw_commands::GameDrawCommands;
use crate::draw::game_debug_view::GameDebugView;

/// Arguments of `view debug`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameViewDebugArguments {
  /// The picture to show in place of the normal one, off going back to it; every view listed with none
  #[argument(choice, usage = "[view|off]")]
  pub(crate) view: Option<GameDebugView>,
}

/// `view debug [view|off]`: lists the renderer's debug views, or shows one instead of the normal picture.
///
/// It changes only the tools' `GamePanels`, so it works without a game, while paused and during replays.
pub(crate) struct GameViewDebugCommand;

impl GameViewDebugCommand {
  /// Creates the line that shows `view`; the normal picture is `view debug off`.
  ///
  /// # Errors
  ///
  /// Refuses arguments outside the declaration, which no view is.
  pub(crate) fn create_view_line(view: GameDebugView) -> Result<String, CommandRefusal> {
    Self::create_line(&GameViewDebugArguments { view: Some(view) })
  }

  /// Shows `view`, or lists the views with the shown one marked when absent.
  fn show(panels: &mut GamePanels, view: Option<GameDebugView>) -> ConsoleAnswer {
    let Some(view) = view else {
      return ConsoleAnswer::succeed(Self::list(panels));
    };

    panels.set_debug_view(view);

    ConsoleAnswer::succeed(vec![match view {
      GameDebugView::Final => format!("Debug view off: {}", view.describe()),
      _ => format!("Showing {}: {}", view.get_name(), view.describe()),
    }])
  }

  /// Lists the views, one line each: name, `(shown)` mark and colours.
  fn list(panels: &GamePanels) -> Vec<String> {
    GameDebugView::ALL
      .into_iter()
      .map(|view| {
        let shown: &str = if view == panels.get_debug_view() {
          " (shown)"
        } else {
          ""
        };

        format!("{}{shown} - {}", view.get_name(), view.describe())
      })
      .collect()
  }
}

impl CommandDeclaration for GameViewDebugCommand {
  const NAME: &'static str = "debug";
  const GROUP: Option<&'static str> = Some(GameDrawCommands::VIEW);
  const ABOUT: &'static str = "lists the pictures the view can show in place of its normal one, with how their \
    colours read; with a view shows it, off going back to the normal picture";

  type Availability = Development;
  type Arguments = GameViewDebugArguments;
}

impl ConsoleDeclaration<GameToolsFamily> for GameViewDebugCommand {
  fn run(line: &mut GameToolsLine<'_>, arguments: GameViewDebugArguments) -> ConsoleReply {
    ConsoleReply::Now(Self::show(line.panels, arguments.view))
  }
}
