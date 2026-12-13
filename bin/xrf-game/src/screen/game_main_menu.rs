use xrf_game_ui::{UiMainMenu, UiMainMenuItem};

use crate::console::commands::game_play_commands::GamePlayCommands;
use crate::console::commands::game_save_commands::GameSaveCommands;
use crate::console::game_console_switch::GameConsoleSwitch;

/// Game side of the main menu: fills its buttons for the flow, handing them over only when changed, and returns clicks
/// as console lines. With no game: Start, Load quick save and Quit. Over a game: Resume, New game, Load quick save,
/// Stop game and Quit.
#[derive(Debug, Default)]
pub(crate) struct GameMainMenu {
  main_menu: UiMainMenu,
}

impl GameMainMenu {
  /// Fills the menu over a game when `is_over_game`, else over none.
  pub(crate) fn fill(&mut self, is_over_game: bool) {
    let items: Vec<UiMainMenuItem> = Self::create_items(is_over_game);

    if self.main_menu.get_items() != items.as_slice() || self.main_menu.is_over_game() != is_over_game {
      self.main_menu.set_items(items, is_over_game);
    }
  }

  /// Lends the menu to the layer build.
  pub(crate) fn lend_main_menu(&mut self) -> &mut UiMainMenu {
    &mut self.main_menu
  }

  /// Takes the console lines of buttons clicked since the last take, in order.
  pub(crate) fn take_asked(&mut self) -> Vec<String> {
    self.main_menu.take_asked()
  }

  /// Creates the buttons over a game when `is_over_game`, else over none.
  pub(crate) fn create_items(is_over_game: bool) -> Vec<UiMainMenuItem> {
    let start: String = GamePlayCommands::create_start_line(GamePlayCommands::MENU_SPAWN);
    let quit: UiMainMenuItem = UiMainMenuItem::new("Quit", GamePlayCommands::QUIT);
    let load: UiMainMenuItem = UiMainMenuItem::new("Load quick save", GameSaveCommands::LOAD);

    if is_over_game {
      vec![
        UiMainMenuItem::new(
          "Resume",
          GamePlayCommands::create_menu_line(Some(GameConsoleSwitch::Off)),
        ),
        UiMainMenuItem::new("New game", start),
        load,
        UiMainMenuItem::new("Stop game", GamePlayCommands::STOP),
        quit,
      ]
    } else {
      vec![UiMainMenuItem::new("Start", start), load, quit]
    }
  }
}
