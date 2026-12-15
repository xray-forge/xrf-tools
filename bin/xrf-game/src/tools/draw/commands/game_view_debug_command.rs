use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration, CommandRefusal};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::tools::devtools::game_panels::GamePanels;
use crate::tools::draw::commands::game_draw_commands::GameDrawCommands;
use crate::tools::draw::game_debug_view::GameDebugView;

/// What `view debug` takes: the picture to show, off for the normal one.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameViewDebugArguments {
  /// The picture to show in place of the normal one, off going back to it; every view listed with none
  #[argument(choice, usage = "[view|off]")]
  pub(crate) view: Option<GameDebugView>,
}

/// `view debug [view|off]`, a verb of the view group beside the `view.` settings: lists the renderer's debug views, or
/// shows one in place of the normal picture, kept with the open panels the game is assembled with (`GamePanels`). It
/// belongs to presentation, so it works without a game, while paused and during replays; the View menu runs it as
/// lines.
pub(crate) struct GameViewDebugCommand;

impl GameViewDebugCommand {
  /// The line showing `view`, the normal picture `view debug off`.
  ///
  /// # Errors
  ///
  /// Refuses what its declaration refuses, which no view is.
  pub(crate) fn create_view_line(view: GameDebugView) -> Result<String, CommandRefusal> {
    Self::create_line(&GameViewDebugArguments { view: Some(view) })
  }

  /// Lists the views with none given, marking the one shown, else shows `view`, the normal picture answered as the
  /// view going back to it.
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

  /// Returns one line per view: name, `(shown)` mark and colours.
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
  const AVAILABILITY: CommandAvailability = CommandAvailability::Development;

  type Arguments = GameViewDebugArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameViewDebugCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameViewDebugArguments) -> ConsoleReply {
    state.with_extension(&Self::signature().format_name(), |panels: &mut GamePanels| {
      ConsoleReply::Now(Self::show(panels, arguments.view))
    })
  }
}
