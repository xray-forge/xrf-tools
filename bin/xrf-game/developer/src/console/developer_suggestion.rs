/// A suggestion the console's drawer lists under its field as a line is typed: the word it offers, a hint shown beside
/// it, dimmer, and the whole line taking it puts in the field.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeveloperSuggestion {
  /// The word offered, as listed.
  pub text: String,
  /// What it is, shown beside it.
  pub hint: String,
  /// The field's line once it is taken.
  pub line: String,
}
