use crate::panel::devtools_panel_kind::DevtoolsPanelKind;

/// Developer panel: a window that draws data the game fills. The game owns each panel and lends the open ones to
/// builds. A panel takes the mouse only while the drawer or tools mode is on.
pub trait DevtoolsPanel {
  fn get_kind(&self) -> DevtoolsPanelKind;

  /// Draws the panel into its window's `ui`.
  fn show(&mut self, ui: &mut egui::Ui);
}
