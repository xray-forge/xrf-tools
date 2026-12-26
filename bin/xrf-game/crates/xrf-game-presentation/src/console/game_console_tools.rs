use xrf_game_command::{CommandAvailability, CommandSignature, CommandValues};
use xrf_game_console::{ConsoleCommandInfo, ConsoleCompletion, ConsoleRegistry, ConsoleReply};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// Commands the game's console runs its lines on, the console's counterpart of `GameOverlayTools`.
///
/// The developer tools' registry wraps presentation's and adds the tools' own state to each line. Presentation's
/// registry (`GameConsole::create_registry`) implements it alone, for a console without tools.
pub trait GameConsoleTools {
  /// Runs line `text` against `state`.
  fn execute(&self, state: GameConsoleState<'_>, text: &str) -> ConsoleReply;

  /// Runs command `name`, a verb by its whole name (`camera pose`), with `values` against `state`.
  fn execute_values(&self, state: GameConsoleState<'_>, name: &str, values: &CommandValues) -> ConsoleReply;

  /// Completes the name `line` starts, as Tab does, against `state`.
  fn complete(&self, state: GameConsoleState<'_>, line: &str) -> ConsoleCompletion;

  /// Lists every command by whole name, as declared (`ConsoleRegistry::list_infos`).
  fn list_infos(&self) -> Vec<ConsoleCommandInfo>;

  /// Returns the signature of the command with the whole name `name` (`ConsoleRegistry::find_signature`).
  fn find_signature(&self, name: &str) -> Option<CommandSignature>;

  /// Returns the kind of run that accepts the line `text` (`ConsoleRegistry::find_availability`).
  fn find_availability(&self, text: &str) -> Option<CommandAvailability>;
}

/// Console without developer tools: presentation's and the server's commands.
impl GameConsoleTools for ConsoleRegistry<GameConsoleFamily> {
  fn execute(&self, mut state: GameConsoleState<'_>, text: &str) -> ConsoleReply {
    Self::execute(self, &mut state, text)
  }

  fn execute_values(&self, mut state: GameConsoleState<'_>, name: &str, values: &CommandValues) -> ConsoleReply {
    Self::execute_values(self, &mut state, name, values)
  }

  fn complete(&self, state: GameConsoleState<'_>, line: &str) -> ConsoleCompletion {
    Self::complete(self, &state, line)
  }

  fn list_infos(&self) -> Vec<ConsoleCommandInfo> {
    Self::list_infos(self)
  }

  fn find_signature(&self, name: &str) -> Option<CommandSignature> {
    Self::find_signature(self, name)
  }

  fn find_availability(&self, text: &str) -> Option<CommandAvailability> {
    Self::find_availability(self, text)
  }
}
