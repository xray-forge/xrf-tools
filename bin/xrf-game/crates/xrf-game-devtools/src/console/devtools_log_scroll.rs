/// Scroll of the console's log, requested by a key or by an entered line.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DevtoolsLogScroll {
  PageUp,
  PageDown,
  /// Scroll to the oldest row.
  Top,
  /// Scroll to the newest row, which the log then follows.
  Bottom,
}

impl DevtoolsLogScroll {
  /// Every scroll that has a key.
  pub(crate) const ALL: [Self; 4] = [Self::PageUp, Self::PageDown, Self::Top, Self::Bottom];

  /// Returns the scroll's keys. Home and End need Control, since alone they move in the typed line.
  pub(crate) fn get_shortcut(self) -> egui::KeyboardShortcut {
    match self {
      Self::PageUp => egui::KeyboardShortcut::new(egui::Modifiers::NONE, egui::Key::PageUp),
      Self::PageDown => egui::KeyboardShortcut::new(egui::Modifiers::NONE, egui::Key::PageDown),
      Self::Top => egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::Home),
      Self::Bottom => egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::End),
    }
  }

  /// Returns the distance to scroll `content` points of rows in a view `height` high; up is positive, as in egui.
  ///
  /// A page keeps the `row` at its edge in view, and an end scrolls as far as the rows reach. Rows that all fit do not
  /// scroll.
  pub(crate) fn get_delta(self, content: f32, height: f32, row: f32) -> f32 {
    if content <= height {
      return 0.0;
    }

    match self {
      Self::PageUp => (height - row).max(row),
      Self::PageDown => -(height - row).max(row),
      Self::Top => content,
      Self::Bottom => -content,
    }
  }
}
