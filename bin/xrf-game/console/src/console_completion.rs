use crate::console_choice::ConsoleChoice;

/// What a line being typed may become: the line completed as far as the words it can still be agree, as Tab completes
/// it, and every choice left. Its first word is a command's or a variable's name, each choice taken to its next dot, so
/// a dotted path is offered a group at a time; a later word is a value of the command's argument in that place, or for
/// `help` a name again.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ConsoleCompletion {
  /// The line completed, with a space after a word that is whole, so what follows is typed next.
  pub line: String,
  /// The choices left in name order for a name and in the argument's own order for a value; one where the line names
  /// one whole; none where nothing fits or the command takes no listed word there.
  pub choices: Vec<ConsoleChoice>,
}
