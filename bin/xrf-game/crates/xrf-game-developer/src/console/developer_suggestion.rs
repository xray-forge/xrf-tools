/// Console suggestion shown while typing: the offered word, a dimmed hint, and the resulting line.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeveloperSuggestion {
  /// Offered word.
  pub text: String,
  /// Hint shown beside it.
  pub hint: String,
  /// Field line after taking it.
  pub line: String,
}
