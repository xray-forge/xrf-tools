/// Listed argument value: the typed word and an optional completion hint.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConsoleValue {
  /// Word as typed.
  pub name: String,
  /// Dimmed meaning shown beside it; empty when the word is self-explanatory.
  pub hint: String,
}

impl ConsoleValue {
  /// Creates value `name` with `hint`.
  pub fn new(name: impl Into<String>, hint: impl Into<String>) -> Self {
    Self {
      name: name.into(),
      hint: hint.into(),
    }
  }
}
