use crate::console::devtools_console::DevtoolsConsole;
use crate::layer::devtools_layout::DevtoolsLayout;
use crate::panel::devtools_panels::DevtoolsPanels;

/// State the developer tools keep between builds: the console and its drawer, the panels' windows, and the strips' last
/// places. It owns no egui context; the game's egui host paints it through a `DevtoolsBuild`.
#[derive(Debug, Default)]
pub struct DevtoolsLayer {
  console: DevtoolsConsole,
  panels: DevtoolsPanels,
  is_open: bool,
  layout: DevtoolsLayout,
}

impl DevtoolsLayer {
  /// Returns whether the console drawer is open.
  pub fn is_open(&self) -> bool {
    self.is_open
  }

  /// Opens or closes the drawer.
  ///
  /// Opened, the console's line takes the keyboard from any other control. Closed, the drawer returns the keyboard to
  /// that line for the next opening, and the host takes it from any panel field, which loses what was typed there.
  pub fn set_open(&mut self, is_open: bool) {
    self.is_open = is_open;

    if is_open {
      self.console.open();
    } else {
      self.console.close();
    }
  }

  pub fn get_console(&self) -> &DevtoolsConsole {
    &self.console
  }

  pub fn get_console_mut(&mut self) -> &mut DevtoolsConsole {
    &mut self.console
  }

  /// Returns the panels' window state: their places, and those closed by their buttons.
  pub fn get_panels_mut(&mut self) -> &mut DevtoolsPanels {
    &mut self.panels
  }

  /// Returns the strips' places in the last build.
  pub fn get_layout(&self) -> DevtoolsLayout {
    self.layout
  }

  /// Keeps the strips' places in a build.
  pub(crate) fn set_layout(&mut self, layout: DevtoolsLayout) {
    self.layout = layout;
  }
}
