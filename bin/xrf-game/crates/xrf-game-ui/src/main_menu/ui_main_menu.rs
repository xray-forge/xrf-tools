use crate::main_menu::ui_main_menu_difficulty::UiMainMenuDifficulty;
use crate::main_menu::ui_main_menu_item::UiMainMenuItem;
use crate::main_menu::ui_main_menu_request::UiMainMenuRequest;

/// Game's main menu: its buttons, a row for each difficulty, whether it shows over a game, and the queued requests of
/// what was clicked.
///
/// It uses no egui types; `UiMainMenuView` draws it.
#[derive(Debug, Default)]
pub struct UiMainMenu {
  items: Vec<UiMainMenuItem>,
  difficulties: Vec<UiMainMenuDifficulty>,
  is_over_game: bool,
  asked: Vec<UiMainMenuRequest>,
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

  /// Shows a row for each of `difficulties` from the next build.
  pub fn set_difficulties(&mut self, difficulties: Vec<UiMainMenuDifficulty>) {
    self.difficulties = difficulties;
  }

  /// Returns the rows of the difficulties, top first.
  pub fn get_difficulties(&self) -> &[UiMainMenuDifficulty] {
    &self.difficulties
  }

  /// Returns whether the menu shows over a game, which it dims.
  pub fn is_over_game(&self) -> bool {
    self.is_over_game
  }

  /// Queues `request` for the game.
  pub fn ask(&mut self, request: UiMainMenuRequest) {
    self.asked.push(request);
  }

  /// Takes the requests queued since the last take, in order.
  pub fn take_asked(&mut self) -> Vec<UiMainMenuRequest> {
    std::mem::take(&mut self.asked)
  }
}
