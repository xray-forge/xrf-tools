/// Where the developer layer's parts stand in a build, laid out once from the top of the window: the bar's strip while
/// tools mode is on, the console's drawer under it while open, and the room left below both, which the panels, the
/// readouts, the toast and a click on the view all take as theirs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeveloperRoom {
  pub bar: Option<egui::Rect>,
  pub drawer: Option<egui::Rect>,
  pub free: egui::Rect,
}

impl Default for DeveloperRoom {
  /// Nothing laid out yet, before the first build.
  fn default() -> Self {
    Self {
      bar: None,
      drawer: None,
      free: egui::Rect::NOTHING,
    }
  }
}
