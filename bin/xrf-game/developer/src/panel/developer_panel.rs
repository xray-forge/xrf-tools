use crate::panel::developer_panel_kind::DeveloperPanelKind;

/// A panel of the developer layer: a window drawing a model the game fills, shown while the game holds it open. It
/// takes the mouse only while the console's drawer is open, as the layer does, and only shows otherwise.
pub trait DeveloperPanel {
  fn get_kind(&self) -> DeveloperPanelKind;

  /// Draws its model into its window's `ui`.
  fn show(&mut self, ui: &mut egui::Ui);
}
