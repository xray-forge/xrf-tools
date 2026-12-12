use crate::panel::devtools_panel_kind::DevtoolsPanelKind;

/// Developer layer panel: a window drawing a game-filled model. The game owns each panel and lends it to builds while
/// open. It takes the mouse only while the drawer or tools mode is on, otherwise only displays.
pub trait DevtoolsPanel {
  fn get_kind(&self) -> DevtoolsPanelKind;

  /// Draws its model into its window's `ui`.
  fn show(&mut self, ui: &mut egui::Ui);
}
