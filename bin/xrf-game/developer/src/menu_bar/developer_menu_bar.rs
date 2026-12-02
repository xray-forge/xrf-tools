use crate::menu_bar::developer_menu::DeveloperMenu;

/// Tools mode's menu bar: menus the game fills, and the console lines their items requested for the game to run. It
/// uses no egui types; `DeveloperMenuBarView` draws it.
#[derive(Debug, Default)]
pub struct DeveloperMenuBar {
  menus: Vec<DeveloperMenu>,
  asked: Vec<String>,
}

impl DeveloperMenuBar {
  /// Shows `menus` from the next build.
  pub fn set_menus(&mut self, menus: Vec<DeveloperMenu>) {
    self.menus = menus;
  }

  pub fn get_menus(&self) -> &[DeveloperMenu] {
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
