use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration, CommandRefusal};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::tools::devtools::game_panels::GamePanels;

/// What `tools` takes: whether tools mode is on, switched with none.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameToolsArguments {
  /// Tools mode on, the menu bar and the panels taking the mouse, or off; switched with none
  pub(crate) switch: Option<bool>,
}

/// `tools [on|off]`: switches tools mode on the open panels the game is assembled with (`GamePanels`). It belongs to
/// presentation, so it works without a game and during replays; F10 and Escape over the tools run it as lines.
pub(crate) struct GameToolsCommand;

impl GameToolsCommand {
  /// The line turning tools mode on where `is_tools`, else off.
  ///
  /// # Errors
  ///
  /// Refuses what its declaration refuses, which no switch is.
  pub(crate) fn create_switch_line(is_tools: bool) -> Result<String, CommandRefusal> {
    Self::create_line(&GameToolsArguments { switch: Some(is_tools) })
  }

  /// Sets tools mode to `switch`, or switches it with none, answering the line that sets the state it stands at.
  fn switch(panels: &mut GamePanels, switch: Option<bool>) -> ConsoleAnswer {
    let is_tools: bool = switch.unwrap_or_else(|| !panels.is_tools());

    panels.set_tools(is_tools);

    ConsoleAnswer::succeed(vec![
      Self::create_switch_line(is_tools).unwrap_or_else(|refusal| refusal.to_string()),
    ])
  }
}

impl CommandDeclaration for GameToolsCommand {
  const NAME: &'static str = "tools";
  const ABOUT: &'static str =
    "switches tools mode, the menu bar and the panels taking the mouse, on or off as given; F10 switches it too";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Development;

  type Arguments = GameToolsArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameToolsCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameToolsArguments) -> ConsoleReply {
    state.with_extension(Self::NAME, |panels: &mut GamePanels| {
      ConsoleReply::Now(Self::switch(panels, arguments.switch))
    })
  }
}
