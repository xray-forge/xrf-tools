/// Completion choice for the word being typed: a name up to its next dot or an argument value, a hint (variable value,
/// command usage, group size or value meaning), and the resulting line.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConsoleChoice {
  /// Offered word.
  pub name: String,
  /// Hint shown beside it.
  pub hint: String,
  /// Line after taking the choice, with a trailing space after a whole word and none after a group, so typing continues
  /// into it.
  pub line: String,
}

impl ConsoleChoice {
  /// Returns whether it names a variable group, such as `view.shadows.`.
  pub fn is_group(&self) -> bool {
    self.name.ends_with('.')
  }
}
