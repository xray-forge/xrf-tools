use crate::console_answer::ConsoleAnswer;
use crate::console_value::ConsoleValue;
use crate::console_variable::ConsoleVariable;

/// Program state the console runs against, which owns the variables.
pub trait ConsoleContext {
  /// Whether the run is a development one, which alone runs the commands declared `Development`: in any other, a line
  /// or a call of one is refused before its words are read, and `help` marks them.
  fn is_development(&self) -> bool;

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

  /// Lists the values of supplied list `list` that only the program state knows, by the name an argument the model
  /// declares supplied gives it (`levels`), each with its completion hint: completion offers them, `help <command>`
  /// lists them and a line's word is held to them, in any case. None where it lists none now (no game played), a
  /// word then taken as given for its command to check. The default lists none.
  fn list_supplied(&self, _list: &str) -> Option<Vec<ConsoleValue>> {
    None
  }
}
