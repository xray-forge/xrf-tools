/// One value an argument of a command takes, as its list offers it: the word typed, and a hint shown beside it where
/// completion lists it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConsoleValue {
  /// The word the command takes, as typed.
  pub name: String,
  /// What it means, shown dimmer beside it; empty where the word says it all.
  pub hint: String,
}

impl ConsoleValue {
  /// The value `name`, hinted `hint`.
  pub fn new(name: impl Into<String>, hint: impl Into<String>) -> Self {
    Self {
      name: name.into(),
      hint: hint.into(),
    }
  }
}
