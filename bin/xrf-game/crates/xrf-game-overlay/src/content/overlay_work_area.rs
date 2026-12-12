use crate::content::overlay_corners::OverlayCorners;

/// Layout of a build, from the top: the strips the content shows (`OverlayContent::show_top`), then the free work area
/// that toasts and view clicks use. The work area holds the corner blocks, the notice beside the top left one, and the
/// panels' room between, so panels never cover a corner or the notice. The paused banner stands at the screen's
/// centre, over all of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OverlayWorkArea {
  pub free: egui::Rect,
  pub corners: OverlayCorners,
  /// Notice in the work area's top right, wrapped to the width beside the top left corner.
  pub notice: Option<egui::Rect>,
  /// Paused banner, centred on the screen.
  pub pause: Option<egui::Rect>,
  /// The panels' room: the work area's full width between the top left corner and the notice above and the bottom
  /// right corner below. Panels shrink in height, never width.
  pub panels: egui::Rect,
}

impl Default for OverlayWorkArea {
  /// Empty layout before the first build.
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
