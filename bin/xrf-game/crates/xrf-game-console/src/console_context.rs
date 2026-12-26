use crate::console_answer::ConsoleAnswer;
use crate::console_value::ConsoleValue;
use crate::console_variable::ConsoleVariable;

/// Program state the console runs against, which owns the variables.
pub trait ConsoleContext {
  /// Returns whether this is a development run, the only kind that runs commands declared `Development`.
  fn is_development(&self) -> bool;

  /// Lists every variable in name order.
  fn list_variables(&self) -> Vec<ConsoleVariable>;

  /// Sets variable `name` to `value` and returns its new value or the refusal.
  fn set_variable(&mut self, name: &str, value: &str) -> ConsoleAnswer;

  /// Describes for `help` variable `name`, with its type and bounds, or the group of variables under dotted path
  /// `name`.
  ///
  /// The default `None` shows only a variable's value and describes no group.
  fn describe_variable(&self, _name: &str) -> Option<Vec<String>> {
    None
  }

  /// Lists the values of supplied list `list` (`levels`), each with a completion hint.
  ///
  /// Completion and `help <command>` show them, and a word must be one of them. `None`, the default, means there is no
  /// list now, such as before a game is played, and the command checks the word itself.
  fn list_supplied(&self, _list: &str) -> Option<Vec<ConsoleValue>> {
    None
  }
}
