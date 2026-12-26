use crate::main_menu::ui_main_menu_ask::UiMainMenuAsk;

/// Main menu button: its label and the request a click makes; a console line is shown as a hint.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UiMainMenuItem {
  pub label: String,
  pub ask: UiMainMenuAsk,
}

impl UiMainMenuItem {
  /// Creates a button labelled `label` that requests the console line `line`.
  pub fn new(label: impl Into<String>, line: impl Into<String>) -> Self {
    Self {
      label: label.into(),
      ask: UiMainMenuAsk::Line(line.into()),
    }
  }

  /// Creates a button labelled `label` that opens the saves window.
  pub fn saves(label: impl Into<String>) -> Self {
    Self {
      label: label.into(),
      ask: UiMainMenuAsk::Saves,
    }
  }

  /// Creates a button labelled `label`, which names the chosen difficulty, that steps to the next one.
  pub fn difficulty(label: impl Into<String>) -> Self {
    Self {
      label: label.into(),
      ask: UiMainMenuAsk::Difficulty,
    }
  }
}
