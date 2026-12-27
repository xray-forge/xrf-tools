use std::fmt::{self, Display, Formatter};

/// Problem in the text of a condition.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExpressionError {
  /// One-based character of the text where the problem starts.
  pub column: usize,
  pub message: String,
}

impl ExpressionError {
  /// Creates the error at byte `offset` of `text`.
  pub(crate) fn new(text: &str, offset: usize, message: impl Into<String>) -> Self {
    Self {
      column: text.char_indices().take_while(|(index, _)| *index < offset).count() + 1,
      message: message.into(),
    }
  }
}

impl Display for ExpressionError {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(formatter, "{} (character {})", self.message, self.column)
  }
}
