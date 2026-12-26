use crate::main_menu::ui_main_menu_ask::UiMainMenuAsk;
use crate::main_menu::ui_main_menu_item::UiMainMenuItem;

/// Game's main menu: its buttons, whether it shows over a game, and the queued requests of clicked buttons.
///
/// It uses no egui types; `UiMainMenuView` draws it.
#[derive(Debug, Default)]
pub struct UiMainMenu {
  items: Vec<UiMainMenuItem>,
  is_over_game: bool,
  asked: Vec<UiMainMenuAsk>,
}

impl UiMainMenu {
  /// Shows `items` from the next build, over a game when `is_over_game`.
  pub fn set_items(&mut self, items: Vec<UiMainMenuItem>, is_over_game: bool) {
    self.items = items;
    self.is_over_game = is_over_game;
  }

  /// Returns the buttons, top first.
  pub fn get_items(&self) -> &[UiMainMenuItem] {
    &self.items
  }

  /// Returns whether the menu shows over a game, which it dims.
  pub fn is_over_game(&self) -> bool {
    self.is_over_game
  }

  /// Queues a button's `ask` for the game.
  pub fn ask(&mut self, ask: UiMainMenuAsk) {
    self.asked.push(ask);
  }

  /// Takes the requests queued since the last take, in order.
  pub fn take_asked(&mut self) -> Vec<UiMainMenuAsk> {
    std::mem::take(&mut self.asked)
  }
}
