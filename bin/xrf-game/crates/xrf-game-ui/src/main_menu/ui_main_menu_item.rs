use crate::main_menu::ui_main_menu_request::UiMainMenuRequest;

/// Main menu button: its label and the request a click makes; a console line is shown as a hint.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UiMainMenuItem {
  pub label: String,
  pub request: UiMainMenuRequest,
}

impl UiMainMenuItem {
  /// Creates a button labelled `label` that requests the console line `line`.
  pub fn new(label: impl Into<String>, line: impl Into<String>) -> Self {
    Self {
      label: label.into(),
      request: UiMainMenuRequest::Line(line.into()),
    }
  }

  /// Creates a button labelled `label` that opens the saves window.
  pub fn saves(label: impl Into<String>) -> Self {
    Self {
      label: label.into(),
      request: UiMainMenuRequest::Saves,
    }
  }
}
