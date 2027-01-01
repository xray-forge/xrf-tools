use xrf_game_command::{CommandArgumentError, CommandSignature, CommandValues};

/// What a command is run with.
#[derive(Clone, Copy, Debug)]
pub(crate) enum ConsoleCall<'c> {
  /// Words after the command's name in a typed line; empty for none.
  Words(&'c str),
  /// Values given instead of a line.
  Values(&'c CommandValues),
}

impl ConsoleCall<'_> {
  /// Returns its values by `signature`, each supplied word held to the list that `list_supplied` gives: in any case
  /// when typed, and exactly when given as a value.
  ///
  /// # Errors
  ///
  /// Returns the reason a word does not read or is not in its list.
  pub(crate) fn read(
    self,
    signature: &CommandSignature,
    list_supplied: impl Fn(&str) -> Option<Vec<String>>,
  ) -> Result<CommandValues, CommandArgumentError> {
    match self {
      Self::Words(words) => CommandValues::read_words(signature, words)?.hold_supplied(signature, &list_supplied, true),
      Self::Values(values) => values.clone().hold_supplied(signature, &list_supplied, false),
    }
  }
}
