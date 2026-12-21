/// Where the console's log is asked to scroll, from the keyboard or by a line entered.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DevtoolsLogScroll {
  PageUp,
  PageDown,
  /// To the oldest row.
  Top,
  /// To the newest row, which the log then follows.
  Bottom,
}

impl DevtoolsLogScroll {
  /// Every scroll, as the keyboard asks for them.
  pub(crate) const ALL: [Self; 4] = [Self::PageUp, Self::PageDown, Self::Top, Self::Bottom];

  /// Returns the keys asking for the scroll. Home and End take Control, bare ones moving in the line typed.
  pub(crate) fn get_shortcut(self) -> egui::KeyboardShortcut {
    match self {
      Self::PageUp => egui::KeyboardShortcut::new(egui::Modifiers::NONE, egui::Key::PageUp),
      Self::PageDown => egui::KeyboardShortcut::new(egui::Modifiers::NONE, egui::Key::PageDown),
      Self::Top => egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::Home),
      Self::Bottom => egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::End),
    }
  }

  /// Returns how far to scroll `content` points of rows in a view `height` high, up being positive as egui scrolls: a
  /// page keeps the `row` at its edge in view, and an end is as far as the rows reach. Rows that all fit do not scroll.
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
