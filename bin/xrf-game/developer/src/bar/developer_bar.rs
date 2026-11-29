use crate::bar::developer_menu::DeveloperMenu;

/// The bar along the top of the console's drawer: its menus, which the game fills, and the console lines their items
/// asked, which the game takes to run as the drawer's own. It names no egui type; `DeveloperBarView` draws it.
#[derive(Debug, Default)]
pub struct DeveloperBar {
  menus: Vec<DeveloperMenu>,
  asked: Vec<String>,
}

impl DeveloperBar {
  /// Shows `menus` from the next build.
  pub fn set_menus(&mut self, menus: Vec<DeveloperMenu>) {
    self.menus = menus;
  }

  pub fn get_menus(&self) -> &[DeveloperMenu] {
    &self.menus
  }

  /// Keeps `line`, an item's, for the game to take.
  pub fn ask(&mut self, line: String) {
    self.asked.push(line);
  }

  /// The console lines its items asked since the last take, in order.
  pub fn take_asked(&mut self) -> Vec<String> {
    std::mem::take(&mut self.asked)
  }
}
