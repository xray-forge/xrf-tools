use xrf_game_console::{ConsoleAnswer, ConsoleContext, ConsoleValue, ConsoleVariable};
use xrf_game_presentation::GameConsoleState;

use crate::devtools::game_panels::GamePanels;

/// State of one line of the tools' commands: presentation's line and the open panels.
///
/// The run's level, variables and supplied lists come from presentation's line, so `help` and completion match the
/// wrapped commands.
pub(crate) struct GameToolsLine<'a> {
  /// Presentation's line, with the server's inside it.
  pub(crate) console: GameConsoleState<'a>,
  /// Open panels, with tools mode, drawings and the debug view.
  pub(crate) panels: &'a mut GamePanels,
}

impl ConsoleContext for GameToolsLine<'_> {
  fn is_development(&self) -> bool {
    self.console.is_development()
  }

  fn list_variables(&self) -> Vec<ConsoleVariable> {
    self.console.list_variables()
  }

  fn set_variable(&mut self, name: &str, value: &str) -> ConsoleAnswer {
    self.console.set_variable(name, value)
  }

  fn describe_variable(&self, name: &str) -> Option<Vec<String>> {
    self.console.describe_variable(name)
  }

  /// Lists what presentation's line lists; the tools add no list.
  fn list_supplied(&self, list: &str) -> Option<Vec<ConsoleValue>> {
    self.console.list_supplied(list)
  }
}
