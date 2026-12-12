/// What the layer shows that an overlay keeps clear of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeveloperOverlayRoom {
  /// The camera readout bottom right, when shown.
  pub camera: Option<egui::Rect>,
}
