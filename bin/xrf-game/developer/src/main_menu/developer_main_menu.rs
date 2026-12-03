use crate::main_menu::developer_main_menu_item::DeveloperMainMenuItem;

/// The game's main menu: buttons the game fills, whether it shows over a game (dimming it) or over none, and the
/// console lines its buttons requested for the game to run. It uses no egui types; `DeveloperMainMenuView` draws it.
#[derive(Debug, Default)]
pub struct DeveloperMainMenu {
  items: Vec<DeveloperMainMenuItem>,
  is_over_game: bool,
  asked: Vec<String>,
}

impl DeveloperMainMenu {
  /// Shows `items` from the next build, over a game when `is_over_game`.
  pub fn set_items(&mut self, items: Vec<DeveloperMainMenuItem>, is_over_game: bool) {
    self.items = items;
    self.is_over_game = is_over_game;
  }

  /// Returns the buttons, top first.
  pub fn get_items(&self) -> &[DeveloperMainMenuItem] {
    &self.items
  }

  /// Returns whether the menu shows over a game, which it dims.
  pub fn is_over_game(&self) -> bool {
    self.is_over_game
  }

  /// Queues a button's `line` for the game.
  pub fn ask(&mut self, line: String) {
    self.asked.push(line);
  }

  /// Takes the console lines buttons requested since the last take, in order.
  pub fn take_asked(&mut self) -> Vec<String> {
    std::mem::take(&mut self.asked)
  }
}
