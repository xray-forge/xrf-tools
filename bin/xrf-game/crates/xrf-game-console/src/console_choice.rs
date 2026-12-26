/// Completion choice for the word being typed: a name up to its next dot, or an argument value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConsoleChoice {
  /// Offered word.
  pub name: String,
  /// Hint shown beside it: a variable's value, a command's usage, a group's size or a value's meaning.
  pub hint: String,
  /// Line after taking the choice, with a trailing space after a whole word and none after a group, whose name
  /// continues.
  pub line: String,
}

impl ConsoleChoice {
  /// Returns whether the choice names a variable group, such as `view.shadows.`.
  pub fn is_group(&self) -> bool {
    self.name.ends_with('.')
  }
}
