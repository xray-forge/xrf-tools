/// Main menu button: its label and the console line a click requests, shown as a hint.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeveloperMainMenuItem {
  /// Label.
  pub label: String,
  /// Console line a click requests, shown as a hint.
  pub line: String,
}

impl DeveloperMainMenuItem {
  /// Creates the button labelled `label` requesting `line`.
  pub fn new(label: impl Into<String>, line: impl Into<String>) -> Self {
    Self {
      label: label.into(),
      line: line.into(),
    }
  }
}
