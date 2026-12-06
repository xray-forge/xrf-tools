/// Developer layer layout of a build, from the top: menu bar in tools mode, drawer when open, and the free work area
/// that toasts and view clicks use. The work area holds the frame readout top left, camera readout bottom right, the
/// notice beside the frame readout, and panels between, so panels never cover the readouts or notice. The paused
/// banner stands at the screen's centre, over all of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeveloperWorkArea {
  pub menu_bar: Option<egui::Rect>,
  pub drawer: Option<egui::Rect>,
  /// Console suggestion popup over its field while shown, within the drawer's height so it never covers readouts or
  /// panels.
  pub suggestions: Option<egui::Rect>,
  pub free: egui::Rect,
  pub frame: Option<egui::Rect>,
  pub camera: Option<egui::Rect>,
  /// Notice in the work area's top right, wrapped to the width beside the frame readout.
  pub notice: Option<egui::Rect>,
  /// Paused banner, centred on the screen.
  pub pause: Option<egui::Rect>,
  /// Panel area: the work area's full width between the frame readout and notice above and the camera readout below.
  /// Panels shrink in height, never width.
  pub panels: egui::Rect,
}

impl Default for DeveloperWorkArea {
  /// Empty layout before the first build.
  fn default() -> Self {
    Self {
      menu_bar: None,
      drawer: None,
      suggestions: None,
      free: egui::Rect::NOTHING,
      frame: None,
      camera: None,
      notice: None,
      pause: None,
      panels: egui::Rect::NOTHING,
    }
  }
}
