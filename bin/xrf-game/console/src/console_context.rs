use crate::console_answer::ConsoleAnswer;
use crate::console_variable::ConsoleVariable;

/// Program state the console runs against, which owns the variables.
pub trait ConsoleContext {
  /// Lists every variable in name order.
  fn list_variables(&self) -> Vec<ConsoleVariable>;

  /// Sets variable `name` to `value`, answering its new value or why it refused.
  fn set_variable(&mut self, name: &str, value: &str) -> ConsoleAnswer;

  /// Describes variable `name` for `help` beyond its value: its type and bounds. The default `None` shows the value
  /// alone.
  fn describe_variable(&self, _name: &str) -> Option<Vec<String>> {
    None
  }
}
