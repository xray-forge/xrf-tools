/// What a build shows in the work area's corners, which the screens and panels keep clear of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OverlayCorners {
  /// The block top left, such as the frame readout, when shown.
  pub top_left: Option<egui::Rect>,
  /// The block bottom right, such as the camera readout, when shown.
  pub bottom_right: Option<egui::Rect>,
}
