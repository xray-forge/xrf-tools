use crate::content::overlay_corners::OverlayCorners;

/// Layout of the last build.
///
/// The strips (`OverlayContent::show_top`) take the top, and the free work area below them holds the corner blocks, the
/// notice and the panels' room between, so panels never cover a corner or the notice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OverlayWorkArea {
  pub free: egui::Rect,
  pub corners: OverlayCorners,
  /// Notice at the work area's top right, wrapped to the width beside the top left corner.
  pub notice: Option<egui::Rect>,
  /// Paused banner, centred on the screen.
  pub pause: Option<egui::Rect>,
  /// Room for panels between the top left corner and notice above and the bottom right corner below, always full width.
  pub panels: egui::Rect,
}

impl Default for OverlayWorkArea {
  /// Creates the empty layout before the first build.
  fn default() -> Self {
    Self {
      free: egui::Rect::NOTHING,
      corners: OverlayCorners::default(),
      notice: None,
      pause: None,
      panels: egui::Rect::NOTHING,
    }
  }
}
