/// One word a line being typed may still become, as a suggestion shows it: the word, a name to its next dot for a group
/// of variables or a value of a command's argument, a hint beside it (a variable's value, a command's use, how many
/// variables a group holds, what a value means), and the whole line taking it leaves.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConsoleChoice {
  /// The word offered, as the suggestion lists it.
  pub name: String,
  /// What it is, shown beside it.
  pub hint: String,
  /// The line once the choice is taken: what was typed before the word, then the word, and a space after a whole word
  /// so what follows is typed next; none after a group, so typing goes on into it.
  pub line: String,
}

impl ConsoleChoice {
  /// Whether it names a group of variables, `view.shadows.`, rather than one command, variable or value.
  pub fn is_group(&self) -> bool {
    self.name.ends_with('.')
  }
}
