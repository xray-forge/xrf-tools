use crate::console::devtools_console::DevtoolsConsole;
use crate::layer::devtools_layout::DevtoolsLayout;
use crate::panel::devtools_panels::DevtoolsPanels;

/// The developer tools' own state over the game: the console and whether its drawer is open, the panels' windows, and
/// where the last build showed the strips. It is painted inside the game's one egui host, lent to each build as a
/// `DevtoolsBuild`; it owns no egui context and knows nothing of who hosts it.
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

  /// Opens or shuts the drawer. Opened, the console's line takes the keyboard from whatever control had it. Shut, the
  /// drawer's keyboard goes back to that line, so it reopens there, and the host takes it from any panel field, which
  /// drops that field's typing.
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

  /// Returns panel window state: positions and close-button closes.
  pub fn get_panels_mut(&mut self) -> &mut DevtoolsPanels {
    &mut self.panels
  }

  /// Returns where the last build showed the strips.
  pub fn get_layout(&self) -> DevtoolsLayout {
    self.layout
  }

  /// Keeps where a build showed the strips.
  pub(crate) fn set_layout(&mut self, layout: DevtoolsLayout) {
    self.layout = layout;
  }
}
