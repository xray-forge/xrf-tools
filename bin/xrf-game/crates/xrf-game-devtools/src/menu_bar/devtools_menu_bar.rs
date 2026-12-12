use crate::menu_bar::devtools_menu::DevtoolsMenu;

/// Tools mode's menu bar: menus the game fills, and the console lines their items requested for the game to run. It
/// uses no egui types; `DevtoolsMenuBarView` draws it.
#[derive(Debug, Default)]
pub struct DevtoolsMenuBar {
  menus: Vec<DevtoolsMenu>,
  asked: Vec<String>,
}

impl DevtoolsMenuBar {
  /// Shows `menus` from the next build.
  pub fn set_menus(&mut self, menus: Vec<DevtoolsMenu>) {
    self.menus = menus;
  }

  pub fn get_menus(&self) -> &[DevtoolsMenu] {
    &self.menus
  }

  /// Queues an item's `line` for the game.
  pub fn ask(&mut self, line: String) {
    self.asked.push(line);
  }

  /// Takes the console lines items requested since the last take, in order.
  pub fn take_asked(&mut self) -> Vec<String> {
    std::mem::take(&mut self.asked)
  }
}
