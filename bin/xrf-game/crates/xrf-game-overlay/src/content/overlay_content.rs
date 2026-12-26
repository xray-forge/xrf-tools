use crate::content::overlay_corners::OverlayCorners;

/// Screens and tools of the game that a build shows besides the host's parts, stage by stage in paint order.
///
/// They belong to other crates but share the host's one egui context, since the renderer takes a single overlay. A
/// build runs every stage again on each pass egui needs to settle a layout. Input arrives in the first pass alone, even
/// if egui discards it, so a stage must add up the clicks of every call.
pub trait OverlayContent {
  /// Paints under everything else, such as the main menu's dim over the game; not called while a level loads.
  fn show_back(&mut self, _ui: &mut egui::Ui) {}

  /// Shows strips across the top, such as the menu bar and the console drawer, which shrink the work area; also shown
  /// while a level loads.
  fn show_top(&mut self, _ui: &mut egui::Ui) {}

  /// Shows blocks in the corners of the work area `free`, such as the readouts, and returns their rects.
  fn show_corners(&mut self, _ui: &mut egui::Ui, _free: egui::Rect) -> OverlayCorners {
    OverlayCorners::default()
  }

  /// Shows the player's screens clear of `corners`, under the host's notice, the paused banner and every panel.
  fn show_screens(&mut self, _ui: &mut egui::Ui, _corners: OverlayCorners) {}

  /// Shows windows within `room`, the space between the corners and the notice, such as the developer panels.
  fn show_panels(&mut self, _ui: &mut egui::Ui, _room: egui::Rect) {}

  /// Shows content in front of the panels, such as the main menu.
  fn show_front(&mut self, _ui: &mut egui::Ui) {}
}
