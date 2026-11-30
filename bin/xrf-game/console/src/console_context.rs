use crate::console_answer::ConsoleAnswer;
use crate::console_variable::ConsoleVariable;

/// What the console runs against: the program's own state, which owns the variables and which its commands change.
pub trait ConsoleContext {
  /// Every variable, in name order.
  fn list_variables(&self) -> Vec<ConsoleVariable>;

  /// Sets the variable `name` to `value`, answering what it now holds or why it does not take the value.
  fn set_variable(&mut self, name: &str, value: &str) -> ConsoleAnswer;

  /// What `help <variable>` says of the variable `name` past its value: what kind of value it takes and the bounds it
  /// is held to, where the context knows them; none where it knows nothing more, so `help` shows its value alone.
  fn describe_variable(&self, _name: &str) -> Option<Vec<String>> {
    None
  }
}
