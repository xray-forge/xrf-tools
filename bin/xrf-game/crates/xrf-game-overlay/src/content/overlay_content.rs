use crate::content::overlay_corners::OverlayCorners;

/// What a build shows besides the host's own parts, lent by the game, stage by stage in the order they paint: every
/// screen and tool is another crate's, and the host owns the one egui context the renderer's overlay pass takes, so
/// they are lent in through this seam rather than built in a context of their own. A stage left out shows nothing.
///
/// A build runs every stage again on each pass egui takes to settle a layout, and input arrives in the first pass
/// alone, even one egui discards: a stage adds each call's clicks, never replaces them.
pub trait OverlayContent {
  /// Paints first, under all else, such as the main menu's dim over the game it holds; never over a load.
  fn show_back(&mut self, _ui: &mut egui::Ui) {}

  /// Shows strips across the top, such as the menu bar and the console drawer, each taking its height from the work
  /// area; shown over a load too.
  fn show_top(&mut self, _ui: &mut egui::Ui) {}

  /// Shows blocks in the corners of `free`, the work area the strips leave, such as the readouts, returning the
  /// rects they take.
  fn show_corners(&mut self, _ui: &mut egui::Ui, _free: egui::Rect) -> OverlayCorners {
    OverlayCorners::default()
  }

  /// Shows the player's screens over the game, keeping clear of the `corners` taken; under the host's notice, the
  /// paused banner and every panel.
  fn show_screens(&mut self, _ui: &mut egui::Ui, _corners: OverlayCorners) {}

  /// Shows windows within `room`, the work area between the corners and the notice, such as the developer panels.
  fn show_panels(&mut self, _ui: &mut egui::Ui, _room: egui::Rect) {}

  /// Shows in front of the panels, such as the main menu.
  fn show_front(&mut self, _ui: &mut egui::Ui) {}
}
