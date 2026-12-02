/// Developer layer layout of a build, from the top: bar in tools mode, drawer when open, and the remaining room that
/// toasts and view clicks use. The room holds the frame readout top left, camera readout bottom right, the notice
/// beside the frame readout, and panels between, so panels never cover the readouts or notice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeveloperRoom {
  pub bar: Option<egui::Rect>,
  pub drawer: Option<egui::Rect>,
  /// Console suggestion popup over its field while shown, within the drawer's height so it never covers readouts or
  /// panels.
  pub suggestions: Option<egui::Rect>,
  pub free: egui::Rect,
  pub frame: Option<egui::Rect>,
  pub camera: Option<egui::Rect>,
  /// Notice in the room's top right, wrapped to the width beside the frame readout.
  pub notice: Option<egui::Rect>,
  /// Panel area: the room's full width between the frame readout and notice above and the camera readout below. Panels
  /// shrink in height, never width.
  pub panels: egui::Rect,
}

impl Default for DeveloperRoom {
  /// Empty layout before the first build.
  fn default() -> Self {
    Self {
      bar: None,
      drawer: None,
      suggestions: None,
      free: egui::Rect::NOTHING,
      frame: None,
      camera: None,
      notice: None,
      panels: egui::Rect::NOTHING,
    }
  }
}
