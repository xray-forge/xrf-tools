use crate::main_menu::ui_main_menu_ask::UiMainMenuAsk;

/// Main menu button: its label and what a click asks, its console line shown as a hint.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UiMainMenuItem {
  pub label: String,
  pub ask: UiMainMenuAsk,
}

impl UiMainMenuItem {
  /// Creates the button labelled `label` requesting console line `line`.
  pub fn new(label: impl Into<String>, line: impl Into<String>) -> Self {
    Self {
      label: label.into(),
      ask: UiMainMenuAsk::Line(line.into()),
    }
  }

  /// Creates the button labelled `label` opening the saves window.
  pub fn saves(label: impl Into<String>) -> Self {
    Self {
      label: label.into(),
      ask: UiMainMenuAsk::Saves,
    }
  }

  /// Creates the button labelled `label`, naming the difficulty chosen, stepping on to the next.
  pub fn difficulty(label: impl Into<String>) -> Self {
    Self {
      label: label.into(),
      ask: UiMainMenuAsk::Difficulty,
    }
  }
}
