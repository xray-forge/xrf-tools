use xrf_game_command::{CommandAvailability, CommandSignature, CommandValues};
use xrf_game_console::{ConsoleCommandInfo, ConsoleCompletion, ConsoleRegistry, ConsoleReply};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// The commands the game's console runs its lines on, as presentation sees them, naming no tool: the console's
/// counterpart of `GameOverlayTools`. Each line is lent presentation's state (`GameConsoleState`); the developer tools'
/// registry wraps presentation's and lends each line their own state beside it, and presentation's registry alone
/// (`GameConsole::create_registry`) is the console with no tools. The game describes its console from it, so a run
/// lists the commands it runs.
pub trait GameConsoleTools {
  /// Runs line `text` against `state`.
  fn execute(&self, state: GameConsoleState<'_>, text: &str) -> ConsoleReply;

  /// Runs command `name`, a group's verb by its whole name (`camera pose`), with `values` against `state`.
  fn execute_values(&self, state: GameConsoleState<'_>, name: &str, values: &CommandValues) -> ConsoleReply;

  /// Completes the name `line` starts, as Tab does, against `state`.
  fn complete(&self, state: GameConsoleState<'_>, line: &str) -> ConsoleCompletion;

  /// Every command a line runs, as declared, by whole name (`ConsoleRegistry::list_infos`).
  fn list_infos(&self) -> Vec<ConsoleCommandInfo>;

  /// The signature of the command `name` runs by its whole name (`ConsoleRegistry::find_signature`).
  fn find_signature(&self, name: &str) -> Option<CommandSignature>;

  /// Which runs hold the command line `text` runs (`ConsoleRegistry::find_availability`).
  fn find_availability(&self, text: &str) -> Option<CommandAvailability>;
}

/// The console with no tools: presentation's commands, the server's among them, run in presentation's state.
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
