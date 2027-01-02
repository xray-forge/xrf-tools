/// Type of a fact or of a function's answer, which decides what a condition may compare it with.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExpressionType {
  /// Condition by itself, never compared.
  Boolean,
  Integer,
  /// Number with a fraction.
  Number,
  /// Name of a definition, or none.
  Definition,
  /// Object of the game, or none.
  Object,
  /// Text, which no condition compares: a misspelt one would never hold, and nothing could tell.
  Text,
}

impl ExpressionType {
  /// Returns whether values of it have an order.
  pub(crate) fn is_number(self) -> bool {
    matches!(self, Self::Integer | Self::Number)
  }

  /// Returns the word for it with its article, for a sentence.
  pub(crate) fn describe(self) -> String {
    let article: &str = if matches!(self, Self::Integer | Self::Object) {
      "an"
    } else {
      "a"
    };

    format!("{article} {}", self.get_name())
  }

  /// Returns the word for it, as a definition writes the type of a field.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Boolean => "boolean",
      Self::Integer => "integer",
      Self::Number => "number",
      Self::Definition => "definition",
      Self::Object => "object",
      Self::Text => "text",
    }
  }
}
