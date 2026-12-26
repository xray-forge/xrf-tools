use crate::console_choice::ConsoleChoice;

/// Tab completion of a typed line: the line extended to the choices' common prefix, and the remaining choices.
///
/// The first word completes command and variable names one dotted segment at a time. Later words complete the command's
/// argument values, or names for `help`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ConsoleCompletion {
  /// Completed line, with a trailing space after a whole word.
  pub line: String,
  /// Remaining choices, names in name order and values in list order; one for a whole name, empty when nothing fits.
  pub choices: Vec<ConsoleChoice>,
}
