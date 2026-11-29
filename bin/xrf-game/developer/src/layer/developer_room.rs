/// Where the developer layer's parts stand in a build, laid out once from the top of the window: the bar's strip while
/// tools mode is on, the console's drawer under it while open, the room left below both, which the toast and a click on
/// the view take as theirs, the frame readout in that room's top left corner and the camera readout in its bottom right,
/// and between the two readouts the panels' room, so the panels' row never covers either.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeveloperRoom {
  pub bar: Option<egui::Rect>,
  pub drawer: Option<egui::Rect>,
  pub free: egui::Rect,
  pub frame: Option<egui::Rect>,
  pub camera: Option<egui::Rect>,
  /// The free room's full width, from under the frame readout to over the camera readout: the panels give way in
  /// height, never in width, so the row holds at any window width.
  pub panels: egui::Rect,
}

impl Default for DeveloperRoom {
  /// Nothing laid out yet, before the first build.
  fn default() -> Self {
    Self {
      bar: None,
      drawer: None,
      free: egui::Rect::NOTHING,
      frame: None,
      camera: None,
      panels: egui::Rect::NOTHING,
    }
  }
}
