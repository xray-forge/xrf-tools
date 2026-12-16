use xrf_game_console::{ConsoleAnswer, ConsoleContext, ConsoleValue, ConsoleVariable};
use xrf_game_presentation::GameConsoleState;

use crate::devtools::game_panels::GamePanels;

/// State one line of the tools' commands runs against: presentation's line, which every wrapped command runs in, and
/// the open panels the tools' commands read and change. It answers the run's level, the variables and every supplied
/// list as presentation's line does, so `help` and completion read the wrapped commands alike.
pub(crate) struct GameToolsLine<'a> {
  /// Presentation's line, the server's inside it.
  pub(crate) console: GameConsoleState<'a>,
  /// The open panels, tools mode, drawings and debug view among them.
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

  /// Lists what presentation's line lists: the tools supply no list of their own.
  fn list_supplied(&self, list: &str) -> Option<Vec<ConsoleValue>> {
    self.console.list_supplied(list)
  }
}
