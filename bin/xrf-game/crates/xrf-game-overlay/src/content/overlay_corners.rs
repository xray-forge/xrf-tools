/// Blocks in the work area's corners, which screens and panels keep clear of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OverlayCorners {
  /// Block at the top left, such as the frame readout, when shown.
  pub top_left: Option<egui::Rect>,
  /// Block at the bottom right, such as the camera readout, when shown.
  pub bottom_right: Option<egui::Rect>,
}
