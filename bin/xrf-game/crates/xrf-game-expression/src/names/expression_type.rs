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
  Entity,
  /// Text, which no condition compares: a misspelt one would never hold, and nothing could tell.
  Text,
}

impl ExpressionType {
  /// Returns the word for it, as a definition writes the type of a field.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Boolean => "boolean",
      Self::Integer => "integer",
      Self::Number => "number",
      Self::Definition => "definition",
      Self::Entity => "entity",
      Self::Text => "text",
    }
  }
}
