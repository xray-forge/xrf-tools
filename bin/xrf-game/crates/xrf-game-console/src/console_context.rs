use crate::console_answer::ConsoleAnswer;
use crate::console_value::ConsoleValue;
use crate::console_variable::ConsoleVariable;

/// Program state the console runs against, which owns the variables.
pub trait ConsoleContext {
  /// Lists every variable in name order.
  fn list_variables(&self) -> Vec<ConsoleVariable>;

  /// Sets variable `name` to `value`, answering its new value or why it refused.
  fn set_variable(&mut self, name: &str, value: &str) -> ConsoleAnswer;

  /// Describes variable `name` for `help` beyond its value: its type and bounds; or, where `name` is no variable, the
  /// group of them its dotted path opens (`view.shadows`) and the line listing it. The default `None` shows a
  /// variable's value alone and names no group.
  fn describe_variable(&self, _name: &str) -> Option<Vec<String>> {
    None
  }

  /// Lists the values command `command`, by its whole name, takes at argument `place` (0 first) that only the program
  /// state knows, such as the levels of the game played, completed after those its `ConsoleArgument` lists. The
  /// default offers none.
  fn list_argument_values(&self, _command: &str, _place: usize) -> Vec<ConsoleValue> {
    Vec::new()
  }
}
