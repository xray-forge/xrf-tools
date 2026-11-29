use crate::panel::developer_panel_kind::DeveloperPanelKind;

/// A panel of the developer layer: a window drawing a model the game fills. The game owns each panel's view and lends
/// it to the layer's build while it holds the panel open. It takes the mouse only while the drawer is open or tools mode
/// is on, as the layer does, and only shows otherwise.
pub trait DeveloperPanel {
  fn get_kind(&self) -> DeveloperPanelKind;

  /// Draws its model into its window's `ui`.
  fn show(&mut self, ui: &mut egui::Ui);
}
