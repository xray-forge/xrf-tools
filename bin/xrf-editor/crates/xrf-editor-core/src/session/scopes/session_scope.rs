use crate::window::InvokingWindow;

/// Holder of an opening: a tool in a window. It stays the same across page loads, so a reloaded page reattaches instead
/// of opening again.
///
/// The window is always the one that invoked the command, never one a page names, so a page cannot reach the openings
/// of another window.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SessionScope {
  /// Window label.
  pub window: String,
  /// Tool within the window: its application id, with an instance number when a window runs two.
  pub tool: String,
}

impl SessionScope {
  /// Creates the scope of `tool` in the window labelled `window`.
  pub fn new(window: impl Into<String>, tool: impl Into<String>) -> Self {
    Self {
      window: window.into(),
      tool: tool.into(),
    }
  }

  /// Creates the scope of `tool` in the window that invoked a command.
  pub fn of(window: &InvokingWindow, tool: impl Into<String>) -> Self {
    Self::new(window.get_label(), tool)
  }
}
