use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, CommandRefusal, Development};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_presentation::{GameConsoleSource, GameLayerContext};

use crate::console::game_tools_family::GameToolsFamily;
use crate::console::game_tools_line::GameToolsLine;
use crate::devtools::game_panels::GamePanels;

/// Arguments of `tools`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameToolsArguments {
  /// Tools mode on, the menu bar and the panels taking the mouse, or off; switched with none
  pub(crate) switch: Option<bool>,
}

/// `tools [on|off]`: switches tools mode.
///
/// It changes only the tools' `GamePanels`, so it works without a game and during replays. F10, and Escape over the
/// tools, run it as a line.
pub(crate) struct GameToolsCommand;

impl GameToolsCommand {
  /// Creates the line that turns tools mode on when `is_tools`, else off.
  ///
  /// # Errors
  ///
  /// Refuses arguments outside the declaration, which no switch is.
  pub(crate) fn create_switch_line(is_tools: bool) -> Result<String, CommandRefusal> {
    Self::create_line(&GameToolsArguments { switch: Some(is_tools) })
  }

  /// Runs the line that turns tools mode on when `is_tools`, else off, as a key's line, so a run that refuses it shows
  /// the reason as a toast.
  pub(crate) fn run_switch_line(context: &mut GameLayerContext<'_>, is_tools: bool) {
    match Self::create_switch_line(is_tools) {
      Ok(line) => {
        context.run_console(&line, GameConsoleSource::Key);
      }
      Err(refusal) => log::error!("The tools key's line is refused: {refusal}"),
    }
  }

  /// Sets tools mode to `switch`, or toggles it when absent, and answers with the line that sets the new state.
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

  type Availability = Development;
  type Arguments = GameToolsArguments;
}

impl ConsoleDeclaration<GameToolsFamily> for GameToolsCommand {
  fn run(line: &mut GameToolsLine<'_>, arguments: GameToolsArguments) -> ConsoleReply {
    ConsoleReply::Now(Self::switch(line.panels, arguments.switch))
  }
}
